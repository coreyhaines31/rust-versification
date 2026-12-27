use crate::rules::{Kind, Rule};
use crate::{format_range, Book, Loc, System, Table};
use serde::Serialize;

/// What kind of numbering difference a [`Difference`] describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DifferenceKind {
    /// Verse for verse, with new numbers.
    Moved,
    /// A split or joined verse.
    Partial,
    /// The `from` verses have no `to` equivalent.
    Absent,
    /// The `to` verses have no `from` equivalent.
    Extra,
    /// The book differs in ways v1 does not encode; see the note.
    NotEncoded,
}

impl DifferenceKind {
    /// The kind's name in JSON output, such as `moved` or `not_encoded`.
    pub fn as_str(self) -> &'static str {
        match self {
            DifferenceKind::Moved => "moved",
            DifferenceKind::Partial => "partial",
            DifferenceKind::Absent => "absent",
            DifferenceKind::Extra => "extra",
            DifferenceKind::NotEncoded => "not_encoded",
        }
    }
}

/// One known numbering difference between a system and its parent for one book.
///
/// Serializes to the JSON `versify --list-differences --json` prints.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Difference {
    /// Serialized as the OSIS book identifier, such as `"Joel"`.
    pub book: Book,
    /// The parent system, such as `eng`.
    pub from: System,
    /// The system the difference defines, such as `hebrew`.
    pub to: System,
    /// The verses in `from`, such as `"Joel 2:28-32"`; `None` when `to` adds verses.
    pub source: Option<String>,
    /// The verses in `to`, such as `"Joel 3:1-5"`; `None` when `to` lacks them.
    pub target: Option<String>,
    pub kind: DifferenceKind,
    pub uncertain: bool,
    pub note: String,
}

impl Table {
    /// Every known numbering difference for `book`, system by system (`hebrew`, `lxx`,
    /// `vulgate`, `byz`), each against its parent system.
    pub fn differences(&self, book: Book) -> Vec<Difference> {
        let mut out = Vec::new();
        for system in System::ALL {
            let Some(parent) = system.parent(book) else {
                continue;
            };
            if !system.covers(book) {
                continue;
            }
            for r in self.rules_for(system, book) {
                let (source, target) = self.describe_rule(r, parent);
                let kind = match r.kind {
                    Kind::Shift => DifferenceKind::Moved,
                    Kind::Part => DifferenceKind::Partial,
                    Kind::Absent => DifferenceKind::Absent,
                    Kind::Extra => DifferenceKind::Extra,
                };
                out.push(Difference {
                    book,
                    from: parent,
                    to: system,
                    source: (r.kind != Kind::Extra).then_some(source),
                    target: (r.kind != Kind::Absent).then_some(target),
                    kind,
                    uncertain: r.uncertain,
                    note: r.note.to_string(),
                });
            }
            if let Some(note) = system.gap(book) {
                out.push(Difference {
                    book,
                    from: parent,
                    to: system,
                    source: None,
                    target: None,
                    kind: DifferenceKind::NotEncoded,
                    uncertain: true,
                    note,
                });
            }
        }
        out
    }

    /// The rule's parent and child spans as references, with open ends filled in.
    fn describe_rule(&self, r: &Rule, parent: System) -> (String, String) {
        let name = r.book.short_name();
        let (p, c) = (r.parent, r.child);
        if p.chapter != p.chapter_end {
            return (
                format!("{name} {}-{}", p.chapter, p.chapter_end),
                format!("{name} {}-{}", c.chapter, c.chapter_end),
            );
        }
        let parent_last = if p.last == 0 {
            self.verse_count(parent, r.book, p.chapter)
        } else {
            p.last
        };
        let child_last = if c.last == 0 {
            c.first + parent_last - p.first
        } else {
            c.last
        };
        let source = format_range(
            r.book,
            Loc::new(p.chapter, p.first),
            Loc::new(p.chapter, parent_last),
        );
        let target = format_range(
            r.book,
            Loc::new(c.chapter, c.first),
            Loc::new(c.chapter, child_last),
        );
        (source, target)
    }
}
