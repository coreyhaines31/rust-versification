//! The versification rules: every known numbering difference between a system and its parent.
//!
//! Written by hand for this project from well-known, published numbering differences (see
//! `src/data/NOTICE.md`). They are the same rules as the Blood version's `src/rules.blood`.

use crate::{Book, System};

/// How a span in a parent system relates to a span in a child system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Verse for verse, with different numbers: parent `c:v` is child `c':v'`.
    Shift,
    /// The verses overlap only in part: each parent verse holds part of each child verse.
    Part,
    /// The parent verses have no equivalent in the child system.
    Absent,
    /// The child verses have no equivalent in the parent system.
    Extra,
}

/// Chapters `chapter..=chapter_end` and, within a single chapter, verses `first..=last`.
/// `last` 0 means "to the end of the chapter". A span over several chapters covers them whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub chapter: u32,
    pub chapter_end: u32,
    pub first: u32,
    pub last: u32,
}

impl Span {
    /// Verses `first..=last` of one chapter (`last` 0 = to the end of the chapter).
    const fn verses(chapter: u32, first: u32, last: u32) -> Span {
        Span {
            chapter,
            chapter_end: chapter,
            first,
            last,
        }
    }

    /// Chapters `chapter..=chapter_end`, whole.
    const fn whole(chapter: u32, chapter_end: u32) -> Span {
        Span {
            chapter,
            chapter_end,
            first: 1,
            last: 0,
        }
    }

    /// The span a rule does not use (the parent of `Extra`, the child of `Absent`).
    const UNUSED: Span = Span {
        chapter: 0,
        chapter_end: 0,
        first: 0,
        last: 0,
    };
}

/// One numbering difference between `system` and its parent system for `book`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub system: System,
    pub book: Book,
    pub kind: Kind,
    /// The span in the parent system (unused for `Extra`).
    pub parent: Span,
    /// The span in `system` (unused for `Absent`).
    pub child: Span,
    /// True when editions disagree or the correspondence is not settled.
    pub uncertain: bool,
    pub note: &'static str,
}

/// Collects the rules of one system.
struct Rules<'a> {
    out: &'a mut Vec<Rule>,
    system: System,
}

impl Rules<'_> {
    fn add(
        &mut self,
        osis: &str,
        kind: Kind,
        parent: Span,
        child: Span,
        uncertain: bool,
        note: &'static str,
    ) {
        let book = Book::from_osis(osis).unwrap_or_else(|| panic!("unknown book {osis}"));
        self.out.push(Rule {
            system: self.system,
            book,
            kind,
            parent,
            child,
            uncertain,
            note,
        });
    }

    /// Parent `pc:pf-pl` is child `cc:cf-...`, verse for verse (`pl` 0 = to the end of the
    /// chapter).
    #[allow(clippy::too_many_arguments)]
    fn shift(
        &mut self,
        osis: &str,
        pc: u32,
        pf: u32,
        pl: u32,
        cc: u32,
        cf: u32,
        note: &'static str,
    ) {
        let cl = if pl == 0 { 0 } else { cf + pl - pf };
        let (parent, child) = (Span::verses(pc, pf, pl), Span::verses(cc, cf, cl));
        self.add(osis, Kind::Shift, parent, child, false, note);
    }

    /// Parent `pc:pf-pl` and child `cc:cf-cl` overlap in part.
    #[allow(clippy::too_many_arguments)]
    fn part(
        &mut self,
        osis: &str,
        pc: u32,
        pf: u32,
        pl: u32,
        cc: u32,
        cf: u32,
        cl: u32,
        note: &'static str,
    ) {
        let (parent, child) = (Span::verses(pc, pf, pl), Span::verses(cc, cf, cl));
        self.add(osis, Kind::Part, parent, child, false, note);
    }

    /// Child `cc:cf-cl` has no parent equivalent.
    fn extra(&mut self, osis: &str, cc: u32, cf: u32, cl: u32, note: &'static str) {
        let child = Span::verses(cc, cf, cl);
        self.add(osis, Kind::Extra, Span::UNUSED, child, false, note);
    }
}

/// Psalms whose Hebrew superscription is verse 1, so Hebrew = English + 1.
const TITLE_ONE: [u32; 58] = [
    3, 4, 5, 6, 7, 8, 9, 12, 18, 19, 20, 21, 22, 30, 31, 34, 36, 38, 39, 40, 41, 42, 44, 45, 46,
    47, 48, 49, 53, 55, 56, 57, 58, 59, 61, 62, 63, 64, 65, 67, 68, 69, 70, 75, 76, 77, 80, 81, 83,
    84, 85, 88, 89, 92, 102, 108, 140, 142,
];

/// Psalms whose Hebrew superscription is verses 1-2, so Hebrew = English + 2.
const TITLE_TWO: [u32; 4] = [51, 52, 54, 60];

/// Every rule, for every system, in a fixed order.
pub fn all_rules() -> Vec<Rule> {
    let mut out = Vec::new();
    hebrew_rules(&mut Rules {
        out: &mut out,
        system: System::Hebrew,
    });
    hebrew_psalm_rules(&mut Rules {
        out: &mut out,
        system: System::Hebrew,
    });
    lxx_rules(&mut Rules {
        out: &mut out,
        system: System::Lxx,
    });
    vulgate_rules(&mut Rules {
        out: &mut out,
        system: System::Vulgate,
    });
    byz_rules(&mut Rules {
        out: &mut out,
        system: System::Byz,
    });
    out
}

/// English to Hebrew (Masoretic) chapter-break and verse differences outside Psalms.
#[rustfmt::skip]
fn hebrew_rules(r: &mut Rules) {
    let brk = "the Hebrew chapter break falls at a different verse";
    r.shift("Gen", 31, 55, 55, 32, 1, brk);
    r.shift("Gen", 32, 1, 32, 32, 2, brk);
    r.shift("Exod", 8, 1, 4, 7, 26, brk);
    r.shift("Exod", 8, 5, 32, 8, 1, brk);
    r.shift("Exod", 22, 1, 1, 21, 37, brk);
    r.shift("Exod", 22, 2, 31, 22, 1, brk);
    r.shift("Lev", 6, 1, 7, 5, 20, brk);
    r.shift("Lev", 6, 8, 30, 6, 1, brk);
    r.shift("Num", 16, 36, 50, 17, 1, brk);
    r.shift("Num", 17, 1, 13, 17, 16, brk);
    r.part("Num", 26, 1, 1, 25, 19, 19, "Hebrew 25:19 is the first half of English 26:1");
    r.part("Num", 26, 1, 1, 26, 1, 1, "Hebrew 26:1 is the second half of English 26:1");
    r.shift("Num", 29, 40, 40, 30, 1, brk);
    r.shift("Num", 30, 1, 16, 30, 2, brk);
    r.shift("Deut", 12, 32, 32, 13, 1, brk);
    r.shift("Deut", 13, 1, 18, 13, 2, brk);
    r.shift("Deut", 22, 30, 30, 23, 1, brk);
    r.shift("Deut", 23, 1, 25, 23, 2, brk);
    r.shift("Deut", 29, 1, 1, 28, 69, brk);
    r.shift("Deut", 29, 2, 29, 29, 1, brk);
    r.part("1Sam", 20, 42, 42, 20, 42, 42, "English 20:42 is split: its first half is Hebrew 20:42");
    r.part("1Sam", 20, 42, 42, 21, 1, 1, "English 20:42 is split: its second half is Hebrew 21:1");
    r.shift("1Sam", 21, 1, 15, 21, 2, brk);
    r.shift("1Sam", 23, 29, 29, 24, 1, brk);
    r.shift("1Sam", 24, 1, 22, 24, 2, brk);
    r.shift("2Sam", 18, 33, 33, 19, 1, brk);
    r.shift("2Sam", 19, 1, 43, 19, 2, brk);
    r.shift("1Kgs", 4, 21, 34, 5, 1, brk);
    r.shift("1Kgs", 5, 1, 18, 5, 15, brk);
    r.part("1Kgs", 22, 43, 43, 22, 43, 43, "English 22:43 is split: its first half is Hebrew 22:43");
    r.part("1Kgs", 22, 43, 43, 22, 44, 44, "English 22:43 is split: its second half is Hebrew 22:44");
    r.shift("1Kgs", 22, 44, 53, 22, 45, "Hebrew splits English 22:43 in two, so later verses are one higher");
    r.shift("2Kgs", 11, 21, 21, 12, 1, brk);
    r.shift("2Kgs", 12, 1, 21, 12, 2, brk);
    r.shift("1Chr", 6, 1, 15, 5, 27, brk);
    r.shift("1Chr", 6, 16, 81, 6, 1, brk);
    r.part("1Chr", 12, 4, 4, 12, 4, 4, "English 12:4 is split: its first half is Hebrew 12:4");
    r.part("1Chr", 12, 4, 4, 12, 5, 5, "English 12:4 is split: its second half is Hebrew 12:5");
    r.shift("1Chr", 12, 5, 40, 12, 6, "Hebrew splits English 12:4 in two, so later verses are one higher");
    r.shift("2Chr", 2, 1, 1, 1, 18, brk);
    r.shift("2Chr", 2, 2, 18, 2, 1, brk);
    r.shift("2Chr", 14, 1, 1, 13, 23, brk);
    r.shift("2Chr", 14, 2, 15, 14, 1, brk);
    r.shift("Neh", 4, 1, 6, 3, 33, brk);
    r.shift("Neh", 4, 7, 23, 4, 1, brk);
    r.add("Neh", Kind::Absent, Span::verses(7, 68, 68), Span::UNUSED, true, "English 7:68 is absent from most Hebrew manuscripts");
    r.shift("Neh", 7, 69, 73, 7, 68, "Hebrew lacks English 7:68, so later verses are one lower");
    r.shift("Neh", 9, 38, 38, 10, 1, brk);
    r.shift("Neh", 10, 1, 39, 10, 2, brk);
    r.shift("Job", 41, 1, 8, 40, 25, brk);
    r.shift("Job", 41, 9, 34, 41, 1, brk);
    r.shift("Eccl", 5, 1, 1, 4, 17, brk);
    r.shift("Eccl", 5, 2, 20, 5, 1, brk);
    r.shift("Song", 6, 13, 13, 7, 1, brk);
    r.shift("Song", 7, 1, 13, 7, 2, brk);
    r.shift("Isa", 9, 1, 1, 8, 23, brk);
    r.shift("Isa", 9, 2, 21, 9, 1, brk);
    r.part("Isa", 63, 19, 19, 63, 19, 19, "Hebrew 63:19 holds English 63:19 and 64:1");
    r.part("Isa", 64, 1, 1, 63, 19, 19, "English 64:1 is the second half of Hebrew 63:19");
    r.shift("Isa", 64, 2, 12, 64, 1, brk);
    r.shift("Jer", 9, 1, 1, 8, 23, brk);
    r.shift("Jer", 9, 2, 26, 9, 1, brk);
    r.shift("Ezek", 20, 45, 49, 21, 1, brk);
    r.shift("Ezek", 21, 1, 32, 21, 6, brk);
    r.shift("Dan", 4, 1, 3, 3, 31, brk);
    r.shift("Dan", 4, 4, 37, 4, 1, brk);
    r.shift("Dan", 5, 31, 31, 6, 1, brk);
    r.shift("Dan", 6, 1, 28, 6, 2, brk);
    r.shift("Hos", 1, 10, 11, 2, 1, brk);
    r.shift("Hos", 2, 1, 23, 2, 3, brk);
    r.shift("Hos", 11, 12, 12, 12, 1, brk);
    r.shift("Hos", 12, 1, 14, 12, 2, brk);
    r.shift("Hos", 13, 16, 16, 14, 1, brk);
    r.shift("Hos", 14, 1, 9, 14, 2, brk);
    r.shift("Joel", 2, 28, 32, 3, 1, "Hebrew makes English 2:28-32 its own chapter 3");
    r.shift("Joel", 3, 1, 21, 4, 1, "Hebrew Joel has four chapters: English chapter 3 is Hebrew chapter 4");
    r.shift("Jonah", 1, 17, 17, 2, 1, brk);
    r.shift("Jonah", 2, 1, 10, 2, 2, brk);
    r.shift("Mic", 5, 1, 1, 4, 14, brk);
    r.shift("Mic", 5, 2, 15, 5, 1, brk);
    r.shift("Nah", 1, 15, 15, 2, 1, brk);
    r.shift("Nah", 2, 1, 13, 2, 2, brk);
    r.shift("Zech", 1, 18, 21, 2, 1, brk);
    r.shift("Zech", 2, 1, 13, 2, 5, brk);
    r.shift("Mal", 4, 1, 6, 3, 19, "Hebrew Malachi has three chapters: English chapter 4 is Hebrew 3:19-24");
}

/// English to Hebrew Psalm superscriptions: Hebrew numbers a Psalm's title as verse 1 (or 1-2).
fn hebrew_psalm_rules(r: &mut Rules) {
    let one =
        "Hebrew numbers the superscription as verse 1; English prints it as an unnumbered heading";
    let two = "Hebrew numbers the superscription as verses 1-2; English prints it as an unnumbered heading";
    let title = "superscription (title); English prints it as an unnumbered heading";
    for c in TITLE_ONE {
        r.extra("Ps", c, 1, 1, title);
        r.shift("Ps", c, 1, 0, c, 2, one);
    }
    for c in TITLE_TWO {
        r.extra("Ps", c, 1, 2, title);
        r.shift("Ps", c, 1, 0, c, 3, two);
    }
    r.extra("Ps", 13, 1, 1, title);
    r.shift("Ps", 13, 1, 4, 13, 2, one);
    r.part(
        "Ps",
        13,
        5,
        6,
        13,
        6,
        6,
        "Hebrew 13:6 holds English 13:5 and 13:6",
    );
}

/// Hebrew to Septuagint (Rahlfs-Hanhart).
#[rustfmt::skip]
fn lxx_rules(r: &mut Rules) {
    let ps = "Greek and Latin number most Psalms one lower: Hebrew 9-10 and 114-115 are joined, 116 and 147 are split";
    r.shift("Ps", 10, 1, 18, 9, 22, "Hebrew Psalms 9 and 10 are one Psalm (9) in Greek and Latin");
    r.add("Ps", Kind::Shift, Span::whole(11, 113), Span::whole(10, 112), false, ps);
    r.shift("Ps", 114, 1, 8, 113, 1, "Hebrew Psalms 114 and 115 are one Psalm (113) in Greek and Latin");
    r.shift("Ps", 115, 1, 18, 113, 9, "Hebrew Psalms 114 and 115 are one Psalm (113) in Greek and Latin");
    r.shift("Ps", 116, 1, 9, 114, 1, "Hebrew Psalm 116 is two Psalms (114 and 115) in Greek and Latin");
    r.shift("Ps", 116, 10, 19, 115, 1, "Hebrew Psalm 116 is two Psalms (114 and 115) in Greek and Latin");
    r.add("Ps", Kind::Shift, Span::whole(117, 146), Span::whole(116, 145), false, ps);
    r.shift("Ps", 147, 1, 11, 146, 1, "Hebrew Psalm 147 is two Psalms (146 and 147) in Greek and Latin");
    r.shift("Ps", 147, 12, 20, 147, 1, "Hebrew Psalm 147 is two Psalms (146 and 147) in Greek and Latin");
    r.extra("Ps", 151, 1, 7, "Psalm 151 is in the Septuagint only");
    r.extra("Dan", 3, 24, 90, "Greek addition: the Prayer of Azariah and the Song of the Three Young Men");
    r.shift("Dan", 3, 24, 33, 3, 91, "the Greek additions take 3:24-90, so the rest of chapter 3 follows them");
    r.add("Mal", Kind::Shift, Span::verses(3, 22, 22), Span::verses(3, 24, 24), true, "the Septuagint puts the verse about the law of Moses after the two Elijah verses");
    r.add("Mal", Kind::Shift, Span::verses(3, 23, 24), Span::verses(3, 22, 23), true, "the Septuagint puts the verse about the law of Moses after the two Elijah verses");
}

/// English (or Septuagint, for Psalms) to Latin Vulgate.
#[rustfmt::skip]
fn vulgate_rules(r: &mut Rules) {
    r.add("Ps", Kind::Absent, Span::verses(151, 1, 7), Span::UNUSED, false, "Psalm 151 is in the Septuagint but not the Vulgate");
    r.extra("Dan", 3, 24, 90, "Greek addition: the Prayer of Azariah and the Song of the Three Young Men");
    r.shift("Dan", 3, 24, 30, 3, 91, "the Greek additions take 3:24-90, so the rest of chapter 3 follows them");
    r.shift("Dan", 4, 1, 3, 3, 98, "the Vulgate ends chapter 3 with English 4:1-3");
    r.shift("Dan", 4, 4, 37, 4, 1, "the Vulgate ends chapter 3 with English 4:1-3");
    r.extra("Dan", 13, 1, 64, "Greek addition: Susanna");
    r.extra("Dan", 14, 1, 42, "Greek addition: Bel and the Dragon");
    r.shift("Hos", 13, 16, 16, 14, 1, "the Vulgate chapter break falls at a different verse");
    r.shift("Hos", 14, 1, 9, 14, 2, "the Vulgate chapter break falls at a different verse");
    r.shift("Jonah", 1, 17, 17, 2, 1, "the Vulgate chapter break falls at a different verse");
    r.shift("Jonah", 2, 1, 10, 2, 2, "the Vulgate chapter break falls at a different verse");
    r.part("2Cor", 13, 12, 13, 13, 12, 12, "Vulgate 13:12 holds English 13:12 and 13:13");
    r.shift("2Cor", 13, 14, 14, 13, 13, "Vulgate 13:12 holds English 13:12 and 13:13, so 13:14 is 13:13");
    r.part("3John", 1, 14, 14, 1, 14, 15, "English 14 is split into Vulgate 14 and 15");
    r.part("Rev", 13, 1, 1, 12, 18, 18, "English 13:1 is split: its first sentence is Vulgate 12:18");
    r.part("Rev", 13, 1, 1, 13, 1, 1, "English 13:1 is split: its first sentence is Vulgate 12:18");
}

/// English to Byzantine Greek New Testament.
fn byz_rules(r: &mut Rules) {
    r.shift(
        "Rom",
        16,
        25,
        27,
        14,
        24,
        "the Byzantine text places the closing doxology after 14:23",
    );
}
