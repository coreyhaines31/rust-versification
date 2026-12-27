use crate::{
    format_range, format_verses, parse_reference, Book, Error, Loc, Reference, System, Table,
};
use serde::Serialize;

/// How a run of source verses relates to its target verses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentKind {
    /// The verse numbers are unchanged.
    Same,
    /// Verse for verse, with new numbers.
    Moved,
    /// A split or joined verse: source and target overlap only in part.
    Partial,
    /// No equivalent in the target system.
    None,
}

impl SegmentKind {
    /// The kind's name in text and JSON output: `same`, `moved`, `partial` or `none`.
    pub fn as_str(self) -> &'static str {
        match self {
            SegmentKind::Same => "same",
            SegmentKind::Moved => "moved",
            SegmentKind::Partial => "partial",
            SegmentKind::None => "none",
        }
    }
}

/// A run of consecutive source verses that map the same way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Segment {
    /// The source verses, such as `"2:28-32"`.
    pub source: String,
    /// The target verses, such as `"3:1-5"`, or `None` when they have no equivalent.
    pub target: Option<String>,
    pub source_start: Loc,
    pub source_end: Loc,
    pub target_start: Option<Loc>,
    pub target_end: Option<Loc>,
    pub kind: SegmentKind,
    pub uncertain: bool,
    pub note: String,
}

/// The result of mapping one reference from one system to another.
///
/// Serializes to the JSON the `versify` command prints.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mapping {
    pub from: System,
    pub to: System,
    /// Serialized as the OSIS book identifier, such as `"Ps"`.
    pub book: Book,
    /// The source reference in canonical form, such as `"Ps 51:1"`.
    pub source: String,
    /// The target verses, such as `"Ps 51:3"` or `"Joel 2:20-27; 3"`; empty when none.
    pub target: String,
    /// Every verse maps verse for verse with no doubt.
    pub exact: bool,
    /// Some source verse lands in more than one target verse.
    pub one_to_many: bool,
    /// Some target verse holds more than one source verse.
    pub many_to_one: bool,
    /// Some part of the mapping is uncertain; see the segment notes.
    pub uncertain: bool,
    /// Some source verse has no equivalent in the target system.
    pub unmapped: bool,
    pub segments: Vec<Segment>,
}

/// One source verse and one place it lands.
#[derive(Clone, Debug)]
struct Pair {
    src: Loc,
    dst: Option<Loc>,
    partial: bool,
    uncertain: bool,
    note: String,
}

impl Pair {
    fn kind(&self) -> SegmentKind {
        match self.dst {
            None => SegmentKind::None,
            Some(_) if self.partial => SegmentKind::Partial,
            Some(d) if d == self.src => SegmentKind::Same,
            Some(_) => SegmentKind::Moved,
        }
    }
}

/// Parses `input` and maps it from one system to another.
pub fn map_reference(input: &str, from: System, to: System) -> Result<Mapping, Error> {
    let r = parse_reference(input)?;
    Table::new().map(&r, from, to)
}

impl Table {
    /// Fills in an open end and checks that both ends exist in `system`.
    pub fn resolve(&self, r: &Reference, system: System) -> Result<(Loc, Loc), Error> {
        let shown = r.book.short_name();
        if !system.covers(r.book) {
            return Err(Error::NotInSystem {
                reference: shown.to_string(),
                system: system.id().to_string(),
            });
        }
        let chapters = self.chapter_count(system, r.book);
        for c in [r.start.chapter, r.end.chapter] {
            if c > chapters {
                return Err(Error::BadReference {
                    input: format!("{shown} {c}"),
                    reason: format!("{} has {chapters} chapters in {system}", r.book.name()),
                });
            }
        }
        let mut end = r.end;
        if end.verse == 0 {
            end.verse = self.verse_count(system, r.book, end.chapter);
        }
        for at in [r.start, end] {
            if !self.exists(system, r.book, at) {
                let n = self.verse_count(system, r.book, at.chapter);
                return Err(Error::BadReference {
                    input: format!("{shown} {}:{}", at.chapter, at.verse),
                    reason: format!(
                        "{} {} has {n} verses in {system}",
                        r.book.name(),
                        at.chapter
                    ),
                });
            }
        }
        Ok((r.start, end))
    }

    /// Maps a reference from one system to another.
    pub fn map(&self, r: &Reference, from: System, to: System) -> Result<Mapping, Error> {
        let (start, end) = self.resolve(r, from)?;
        if !to.covers(r.book) {
            return Err(Error::NotInSystem {
                reference: r.book.short_name().to_string(),
                system: to.id().to_string(),
            });
        }
        let mut pairs = Vec::new();
        for c in start.chapter..=end.chapter {
            let first = if c == start.chapter { start.verse } else { 1 };
            let last = if c == end.chapter {
                end.verse
            } else {
                self.verse_count(from, r.book, c)
            };
            for v in first..=last {
                let at = Loc::new(c, v);
                if !self.exists(from, r.book, at) {
                    continue;
                }
                for h in self.map_verse(r.book, at, from, to) {
                    pairs.push(Pair {
                        src: at,
                        dst: h.at,
                        partial: h.partial,
                        uncertain: h.uncertain,
                        note: h.notes.join("; "),
                    });
                }
            }
        }

        let mut one_to_many = false;
        let mut many_to_one = false;
        let mut uncertain = false;
        let mut unmapped = false;
        let mut exact = true;
        for (i, p) in pairs.iter().enumerate() {
            uncertain |= p.uncertain;
            if p.partial || p.uncertain {
                exact = false;
            }
            let Some(d) = p.dst else {
                unmapped = true;
                exact = false;
                continue;
            };
            for (j, q) in pairs.iter().enumerate() {
                if j == i {
                    continue;
                }
                if q.src == p.src && q.dst.is_some() {
                    one_to_many = true;
                }
                if q.dst == Some(d) && q.src != p.src {
                    many_to_one = true;
                }
            }
        }

        // Keep the reader's form: verses stay verses, and only a chapter reference reads as one.
        let source = if r.end.verse == 0 {
            self.describe(r.book, from, &[(start, end)])
        } else {
            format_range(r.book, start, end)
        };
        Ok(Mapping {
            from,
            to,
            book: r.book,
            source,
            target: self.summarize(r.book, to, &pairs),
            exact,
            one_to_many,
            many_to_one,
            uncertain,
            unmapped,
            segments: group(&pairs),
        })
    }

    /// Lists the distinct target verses in order as ranges: `"Joel 2:20-27; 3:1-5"`, or
    /// `"Joel 4"` for a whole chapter. Empty when no verse has an equivalent.
    fn summarize(&self, book: Book, system: System, pairs: &[Pair]) -> String {
        let mut seen: Vec<Loc> = Vec::new();
        for d in pairs.iter().filter_map(|p| p.dst) {
            if !seen.contains(&d) {
                seen.push(d);
            }
        }
        if seen.is_empty() {
            return String::new();
        }
        let mut ranges: Vec<(Loc, Loc)> = Vec::new();
        for d in seen {
            match ranges.last_mut() {
                Some((_, end)) if end.chapter == d.chapter && end.verse + 1 == d.verse => *end = d,
                _ => ranges.push((d, d)),
            }
        }
        self.describe(book, system, &ranges)
    }

    /// Writes ranges (each within one chapter, or one resolved range) with the book name once,
    /// writing whole chapters as chapter numbers: `"Gen 1-2"`, `"Joel 3:1-5"`.
    fn describe(&self, book: Book, system: System, ranges: &[(Loc, Loc)]) -> String {
        let whole_chapter = |c: u32, s: Loc, e: Loc| {
            s.chapter == c
                && s.verse == 1
                && e.chapter == c
                && e.verse == self.verse_count(system, book, c)
        };
        let mut parts = Vec::new();
        let mut i = 0;
        while i < ranges.len() {
            let (s, e) = ranges[i];
            if s.verse == 1 && e.verse == self.verse_count(system, book, e.chapter) {
                // Consecutive whole chapters collapse to `A-B`.
                let mut last = e.chapter;
                let mut j = i + 1;
                while j < ranges.len() && whole_chapter(last + 1, ranges[j].0, ranges[j].1) {
                    last += 1;
                    j += 1;
                }
                parts.push(if last == s.chapter {
                    s.chapter.to_string()
                } else {
                    format!("{}-{last}", s.chapter)
                });
                i = j;
            } else {
                parts.push(if s.chapter == e.chapter {
                    format_verses(s.chapter, s.verse, e.verse)
                } else {
                    format!("{}:{}-{}:{}", s.chapter, s.verse, e.chapter, e.verse)
                });
                i += 1;
            }
        }
        format!("{} {}", book.short_name(), parts.join("; "))
    }
}

/// How the next pair of a run steps from the last one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Source and target both advance by one verse.
    Both,
    /// Only the source advances.
    Source,
    /// Only the target advances.
    Target,
}

/// Joins consecutive pairs that map the same way into segments.
fn group(pairs: &[Pair]) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < pairs.len() {
        let p = &pairs[i];
        let kind = p.kind();
        let mut last = p;
        let mut mode: Option<Step> = None;
        let mut j = i + 1;
        while j < pairs.len() {
            let q = &pairs[j];
            if q.kind() != kind
                || q.uncertain != p.uncertain
                || q.note != p.note
                || q.src.chapter != p.src.chapter
            {
                break;
            }
            let next_src = q.src.verse == last.src.verse + 1;
            let same_src = q.src.verse == last.src.verse;
            let partial = kind == SegmentKind::Partial;
            let step = match (last.dst, q.dst) {
                (None, None) if next_src => Some(Step::Source),
                (Some(a), Some(b)) if b.chapter == a.chapter => {
                    if next_src && b.verse == a.verse + 1 {
                        Some(Step::Both)
                    } else if partial && next_src && b.verse == a.verse {
                        Some(Step::Source)
                    } else if partial && same_src && b.verse == a.verse + 1 {
                        Some(Step::Target)
                    } else {
                        None
                    }
                }
                _ => None,
            };
            match (step, mode) {
                (None, _) => break,
                (Some(s), Some(m)) if s != m => break,
                (Some(s), _) => mode = Some(s),
            }
            last = q;
            j += 1;
        }
        let target = match (p.dst, last.dst) {
            (Some(a), Some(b)) => Some(format_verses(a.chapter, a.verse, b.verse)),
            _ => None,
        };
        out.push(Segment {
            source: format_verses(p.src.chapter, p.src.verse, last.src.verse),
            target,
            source_start: p.src,
            source_end: last.src,
            target_start: p.dst,
            target_end: last.dst,
            kind,
            uncertain: p.uncertain,
            note: p.note.clone(),
        });
        i = j;
    }
    out
}
