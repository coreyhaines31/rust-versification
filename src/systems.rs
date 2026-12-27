use crate::{Book, Error};
use serde::{Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// A way of numbering chapters and verses.
///
/// Each system other than `Eng` is defined by its differences from a parent system, book by
/// book: `Hebrew` from `Eng`, `Lxx` from `Hebrew`, `Vulgate` from `Lxx` in Psalms and from `Eng`
/// elsewhere, and `Byz` from `Eng`. Where no rule applies, a verse keeps its number.
///
/// Displays and serializes as its identifier, such as `"hebrew"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum System {
    /// The common Protestant English numbering (KJV and most modern English Bibles).
    Eng,
    /// The Hebrew Masoretic Text as numbered in BHS (also called `org`).
    Hebrew,
    /// The Greek Septuagint as numbered in Rahlfs-Hanhart. Old Testament only.
    Lxx,
    /// The Latin Vulgate (Clementine and Stuttgart numbering).
    Vulgate,
    /// The Byzantine (Majority) Greek New Testament (Robinson-Pierpont). New Testament only.
    Byz,
}

impl System {
    /// Every system, `Eng` first.
    pub const ALL: [System; 5] = [
        System::Eng,
        System::Hebrew,
        System::Lxx,
        System::Vulgate,
        System::Byz,
    ];

    /// The system's identifier: `eng`, `hebrew`, `lxx`, `vulgate` or `byz`.
    pub fn id(self) -> &'static str {
        self.aliases()[0]
    }

    /// Every name the system accepts, its identifier first.
    pub fn aliases(self) -> &'static [&'static str] {
        match self {
            System::Eng => &["eng", "english", "kjv", "en"],
            System::Hebrew => &["hebrew", "org", "heb", "masoretic", "mt", "bhs"],
            System::Lxx => &["lxx", "septuagint", "greek", "rahlfs", "gr"],
            System::Vulgate => &["vulgate", "vul", "vulg", "latin", "la"],
            System::Byz => &["byz", "byzantine", "majority", "rp"],
        }
    }

    /// A one-line description.
    pub fn title(self) -> &'static str {
        match self {
            System::Eng => "English: the common Protestant English numbering (KJV and most modern English Bibles)",
            System::Hebrew => "Hebrew: the Masoretic Text as numbered in BHS",
            System::Lxx => "Greek Septuagint as numbered in Rahlfs-Hanhart (Old Testament only)",
            System::Vulgate => "Latin Vulgate (Clementine and Stuttgart numbering)",
            System::Byz => "Byzantine Greek New Testament, Robinson-Pierpont (New Testament only)",
        }
    }

    /// Reads a system name or alias, ignoring case and surrounding spaces: `"eng"`, `"org"`,
    /// `"Hebrew"`, `"LXX"`.
    pub fn parse(input: &str) -> Result<System, Error> {
        let key = input.trim_ascii().to_ascii_lowercase();
        System::ALL
            .into_iter()
            .find(|s| s.aliases().contains(&key.as_str()))
            .ok_or_else(|| Error::UnknownSystem {
                input: input.to_string(),
            })
    }

    /// True when the system numbers this book at all.
    pub fn covers(self, book: Book) -> bool {
        match self {
            System::Eng | System::Vulgate => true,
            System::Hebrew | System::Lxx => book.is_old_testament(),
            System::Byz => !book.is_old_testament(),
        }
    }

    /// The system whose numbering this one is described against, for one book. `Eng` has none.
    pub fn parent(self, book: Book) -> Option<System> {
        match self {
            System::Eng => None,
            System::Hebrew | System::Byz => Some(System::Eng),
            System::Lxx => Some(System::Hebrew),
            System::Vulgate if book.osis() == "Ps" => Some(System::Lxx),
            System::Vulgate => Some(System::Eng),
        }
    }

    /// The system, then its parent, and so on up to `Eng`.
    pub fn lineage(self, book: Book) -> Vec<System> {
        std::iter::successors(Some(self), |s| s.parent(book)).collect()
    }

    /// Why numbering in this book is not fully encoded for this system, if it is not. Verses that
    /// no rule covers are then assumed to keep their parent's number, and are marked uncertain.
    pub fn gap(self, book: Book) -> Option<String> {
        let note = match (self, book.osis()) {
            (System::Lxx, "Exod") => "Septuagint Exodus 35-40 orders the tabernacle account differently; that order is not encoded",
            (System::Lxx, "1Kgs") => "Septuagint 3 Kingdoms adds and moves passages (such as 2:35a-o and 12:24a-z); those are not encoded",
            (System::Lxx, "Ezra" | "Neh") => "Rahlfs prints Ezra and Nehemiah as 2 Esdras (Nehemiah 1-13 is 2 Esdras 11-23); that is not encoded",
            (System::Lxx, "Esth") => "Greek Esther adds six passages (Additions A-F); those are not encoded",
            (System::Lxx, "Job") => "Greek Job is shorter than the Hebrew; verse-by-verse differences are not encoded",
            (System::Lxx, "Prov") => "Septuagint Proverbs 24-31 orders sections differently; that order is not encoded",
            (System::Lxx, "Jer") => "Septuagint Jeremiah moves the oracles against the nations (Hebrew 46-51) after 25:13 and renumbers chapters 25-51; that is not encoded",
            (System::Lxx, "Dan") => "Old Greek and Theodotion differ in Daniel 4-6; only the chapter 3 additions are encoded",
            (System::Vulgate, "1Sam" | "1Kgs" | "Neh" | "Job" | "Eccl" | "Song" | "Hos") => {
                return Some(format!(
                    "Vulgate numbering in {} differs from English in places that are not encoded; other verses are assumed to match eng",
                    book.name()
                ));
            }
            (System::Vulgate, "Esth") => "Vulgate Esther adds the Greek passages as 10:4-16:24; those are not encoded",
            _ => return None,
        };
        Some(note.to_string())
    }

    /// Position in [`System::ALL`].
    pub(crate) fn index(self) -> usize {
        self as usize
    }
}

impl fmt::Display for System {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

impl FromStr for System {
    type Err = Error;

    fn from_str(s: &str) -> Result<System, Error> {
        System::parse(s)
    }
}

impl Serialize for System {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}
