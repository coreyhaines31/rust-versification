use crate::data::{eng_chapters, eng_verses};
use crate::rules::{all_rules, Kind, Rule, Span};
use crate::{Book, Loc, System};

/// Where one verse lands in another system: `at` is `None` when it has no equivalent there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub at: Option<Loc>,
    /// The two verses overlap only in part (a verse was split or joined).
    pub partial: bool,
    /// Editions disagree, or this book's numbering is not fully encoded.
    pub uncertain: bool,
    pub notes: Vec<String>,
}

impl Hit {
    fn new(at: Option<Loc>, partial: bool, uncertain: bool, note: &str) -> Hit {
        let notes = if note.is_empty() {
            Vec::new()
        } else {
            vec![note.to_string()]
        };
        Hit {
            at,
            partial,
            uncertain,
            notes,
        }
    }
}

/// The versification rules, ready to answer questions. Build one with [`Table::new`] and reuse
/// it for many lookups.
#[derive(Clone, Debug)]
pub struct Table {
    /// Rules grouped by system, then book, each group in declaration order.
    rules: Vec<Vec<Rule>>,
}

impl Default for Table {
    fn default() -> Table {
        Table::new()
    }
}

/// True when parent verse `c:v` (known to exist in the parent) lies in span `s`.
fn in_parent_span(s: Span, c: u32, v: u32) -> bool {
    if c < s.chapter || c > s.chapter_end {
        false
    } else if s.chapter != s.chapter_end {
        true
    } else {
        v >= s.first && (s.last == 0 || v <= s.last)
    }
}

/// True when `c:v` lies in an explicit span (one chapter, `last` set).
fn in_closed_span(s: Span, c: u32, v: u32) -> bool {
    c >= s.chapter && c <= s.chapter_end && v >= s.first && v <= s.last
}

/// The child verse a `Shift` rule gives parent verse `c:v`, if the rule covers it.
fn shift_down(r: &Rule, c: u32, v: u32) -> Option<Loc> {
    if !in_parent_span(r.parent, c, v) {
        return None;
    }
    if r.parent.chapter != r.parent.chapter_end {
        return Some(Loc::new(r.child.chapter + c - r.parent.chapter, v));
    }
    Some(Loc::new(
        r.child.chapter,
        r.child.first + v - r.parent.first,
    ))
}

impl Table {
    /// Loads every built-in rule.
    pub fn new() -> Table {
        let mut rules = vec![Vec::new(); System::ALL.len() * 66];
        for r in all_rules() {
            rules[Table::slot(r.system, r.book)].push(r);
        }
        Table { rules }
    }

    fn slot(system: System, book: Book) -> usize {
        system.index() * 66 + book.index()
    }

    /// The rules that define `system` against its parent for `book`.
    pub fn rules_for(&self, system: System, book: Book) -> &[Rule] {
        &self.rules[Table::slot(system, book)]
    }

    /// The parent verse a `Shift` rule gives child verse `c:v`, if the rule covers it.
    fn shift_up(&self, r: &Rule, parent: System, c: u32, v: u32) -> Option<Loc> {
        if c < r.child.chapter || c > r.child.chapter_end || v == 0 {
            return None;
        }
        let at = if r.child.chapter != r.child.chapter_end {
            Loc::new(r.parent.chapter + c - r.child.chapter, v)
        } else {
            if v < r.child.first || (r.child.last != 0 && v > r.child.last) {
                return None;
            }
            Loc::new(r.parent.chapter, r.parent.first + v - r.child.first)
        };
        if r.child.last == 0 && !self.exists(parent, r.book, at) {
            return None;
        }
        Some(at)
    }

    /// True when `system` has verse `at` in `book`.
    pub fn exists(&self, system: System, book: Book, at: Loc) -> bool {
        if at.chapter == 0 || at.verse == 0 || !system.covers(book) {
            return false;
        }
        let Some(parent) = system.parent(book) else {
            return at.verse <= eng_verses(book, at.chapter);
        };
        let mut moved_away = false;
        for r in self.rules_for(system, book) {
            match r.kind {
                Kind::Shift => {
                    if self.shift_up(r, parent, at.chapter, at.verse).is_some() {
                        return true;
                    }
                }
                Kind::Part | Kind::Extra => {
                    if in_closed_span(r.child, at.chapter, at.verse) {
                        return true;
                    }
                }
                Kind::Absent => {}
            }
            if r.kind != Kind::Extra && in_parent_span(r.parent, at.chapter, at.verse) {
                moved_away = true;
            }
        }
        !moved_away && self.exists(parent, book, at)
    }

    /// How many verses chapter `chapter` of `book` has in `system` (0 if it has no such
    /// chapter).
    pub fn verse_count(&self, system: System, book: Book, chapter: u32) -> u32 {
        if !system.covers(book) {
            return 0;
        }
        let Some(parent) = system.parent(book) else {
            return eng_verses(book, chapter);
        };
        // The highest verse any rule or the parent could put in this chapter; then step down to
        // the last one that exists.
        let mut bound = self.verse_count(parent, book, chapter);
        for r in self.rules_for(system, book) {
            if r.kind == Kind::Absent || chapter < r.child.chapter || chapter > r.child.chapter_end
            {
                continue;
            }
            if r.child.last != 0 {
                bound = bound.max(r.child.last);
            } else if r.child.chapter != r.child.chapter_end {
                let from = r.parent.chapter + chapter - r.child.chapter;
                bound = bound.max(self.verse_count(parent, book, from));
            } else {
                let n = self.verse_count(parent, book, r.parent.chapter);
                if n >= r.parent.first {
                    bound = bound.max(r.child.first + n - r.parent.first);
                }
            }
        }
        (1..=bound)
            .rev()
            .find(|&v| self.exists(system, book, Loc::new(chapter, v)))
            .unwrap_or(0)
    }

    /// How many chapters `book` has in `system` (0 if the system does not number it).
    pub fn chapter_count(&self, system: System, book: Book) -> u32 {
        if !system.covers(book) {
            return 0;
        }
        let Some(parent) = system.parent(book) else {
            return eng_chapters(book);
        };
        let mut bound = self.chapter_count(parent, book);
        for r in self.rules_for(system, book) {
            if r.kind != Kind::Absent {
                bound = bound.max(r.child.chapter_end);
            }
        }
        (1..=bound)
            .rev()
            .find(|&c| self.verse_count(system, book, c) > 0)
            .unwrap_or(0)
    }

    /// Where `system` verse `at` lands in its parent system: one step up the lineage.
    fn up(&self, system: System, parent: System, book: Book, at: Loc) -> Vec<Hit> {
        let mut out = Vec::new();
        for r in self.rules_for(system, book) {
            match r.kind {
                Kind::Shift => {
                    if let Some(p) = self.shift_up(r, parent, at.chapter, at.verse) {
                        out.push(Hit::new(Some(p), false, r.uncertain, r.note));
                    }
                }
                Kind::Part => {
                    if in_closed_span(r.child, at.chapter, at.verse) {
                        for v in r.parent.first..=r.parent.last {
                            let p = Loc::new(r.parent.chapter, v);
                            out.push(Hit::new(Some(p), true, r.uncertain, r.note));
                        }
                    }
                }
                Kind::Extra => {
                    if in_closed_span(r.child, at.chapter, at.verse) {
                        out.push(Hit::new(None, false, r.uncertain, r.note));
                    }
                }
                Kind::Absent => {}
            }
        }
        if out.is_empty() {
            out.push(Table::same(system, book, at));
        }
        out
    }

    /// Where parent verse `at` lands in `system`: one step down the lineage.
    fn down(&self, system: System, book: Book, at: Loc) -> Vec<Hit> {
        let mut out = Vec::new();
        for r in self.rules_for(system, book) {
            match r.kind {
                Kind::Shift => {
                    if let Some(c) = shift_down(r, at.chapter, at.verse) {
                        out.push(Hit::new(Some(c), false, r.uncertain, r.note));
                    }
                }
                Kind::Part => {
                    if in_closed_span(r.parent, at.chapter, at.verse) {
                        for v in r.child.first..=r.child.last {
                            let c = Loc::new(r.child.chapter, v);
                            out.push(Hit::new(Some(c), true, r.uncertain, r.note));
                        }
                    }
                }
                Kind::Absent => {
                    if in_closed_span(r.parent, at.chapter, at.verse) {
                        out.push(Hit::new(None, false, r.uncertain, r.note));
                    }
                }
                Kind::Extra => {}
            }
        }
        if out.is_empty() {
            out.push(Table::same(system, book, at));
        }
        out
    }

    /// A verse no rule moves keeps its number; it is uncertain where the book is not fully
    /// encoded.
    fn same(system: System, book: Book, at: Loc) -> Hit {
        match system.gap(book) {
            Some(note) => Hit::new(Some(at), false, true, &note),
            None => Hit::new(Some(at), false, false, ""),
        }
    }

    /// Applies one step to every hit, combining flags and notes, and drops repeated verses.
    fn step(
        &self,
        hits: Vec<Hit>,
        system: System,
        parent: System,
        book: Book,
        going_up: bool,
    ) -> Vec<Hit> {
        let mut out: Vec<Hit> = Vec::new();
        for h in hits {
            let Some(at) = h.at else {
                out.push(h);
                continue;
            };
            let next = if going_up {
                self.up(system, parent, book, at)
            } else {
                self.down(system, book, at)
            };
            for n in next {
                let mut notes = h.notes.clone();
                for note in n.notes {
                    if !notes.contains(&note) {
                        notes.push(note);
                    }
                }
                let merged = Hit {
                    at: n.at,
                    partial: h.partial || n.partial,
                    uncertain: h.uncertain || n.uncertain,
                    notes,
                };
                // A verse with no equivalent is never a repeat; a landing verse is kept once.
                let repeat = merged.at.is_some() && out.iter().any(|o| o.at == merged.at);
                if !repeat {
                    out.push(merged);
                }
            }
        }
        out
    }

    /// Where verse `at` of `from` lands in `to`. The verse must exist in `from` and both systems
    /// must cover the book. Most verses give one hit; a split verse gives several, and a verse
    /// with no equivalent gives one hit whose `at` is `None`.
    pub fn map_verse(&self, book: Book, at: Loc, from: System, to: System) -> Vec<Hit> {
        let up_line = from.lineage(book);
        let down_line = to.lineage(book);
        let mut hits = vec![Hit::new(Some(at), false, false, "")];
        // Climb from `from` to the closest system both lineages share, then descend to `to`.
        let mut meet = 0;
        while !down_line.contains(&up_line[meet]) {
            hits = self.step(hits, up_line[meet], up_line[meet + 1], book, true);
            meet += 1;
        }
        let shared = up_line[meet];
        let k = down_line
            .iter()
            .position(|&s| s == shared)
            .expect("lineages share a system");
        // down_line[k] is the shared system; descend through down_line[k - 1] .. down_line[0].
        for j in (1..=k).rev() {
            hits = self.step(hits, down_line[j - 1], down_line[j], book, false);
        }
        hits
    }
}
