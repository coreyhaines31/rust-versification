use crate::Error;
use serde::{Serialize, Serializer};

/// OSIS book identifiers, Genesis first.
const OSIS: [&str; 66] = [
    "Gen", "Exod", "Lev", "Num", "Deut", "Josh", "Judg", "Ruth", "1Sam", "2Sam", "1Kgs", "2Kgs",
    "1Chr", "2Chr", "Ezra", "Neh", "Esth", "Job", "Ps", "Prov", "Eccl", "Song", "Isa", "Jer",
    "Lam", "Ezek", "Dan", "Hos", "Joel", "Amos", "Obad", "Jonah", "Mic", "Nah", "Hab", "Zeph",
    "Hag", "Zech", "Mal", "Matt", "Mark", "Luke", "John", "Acts", "Rom", "1Cor", "2Cor", "Gal",
    "Eph", "Phil", "Col", "1Thess", "2Thess", "1Tim", "2Tim", "Titus", "Phlm", "Heb", "Jas",
    "1Pet", "2Pet", "1John", "2John", "3John", "Jude", "Rev",
];

/// Short display names, used when printing references.
const SHORT: [&str; 66] = [
    "Gen", "Exod", "Lev", "Num", "Deut", "Josh", "Judg", "Ruth", "1 Sam", "2 Sam", "1 Kgs",
    "2 Kgs", "1 Chr", "2 Chr", "Ezra", "Neh", "Esth", "Job", "Ps", "Prov", "Eccl", "Song", "Isa",
    "Jer", "Lam", "Ezek", "Dan", "Hos", "Joel", "Amos", "Obad", "Jonah", "Mic", "Nah", "Hab",
    "Zeph", "Hag", "Zech", "Mal", "Matt", "Mark", "Luke", "John", "Acts", "Rom", "1 Cor", "2 Cor",
    "Gal", "Eph", "Phil", "Col", "1 Thess", "2 Thess", "1 Tim", "2 Tim", "Titus", "Phlm", "Heb",
    "Jas", "1 Pet", "2 Pet", "1 John", "2 John", "3 John", "Jude", "Rev",
];

/// Full English names.
const NAMES: [&str; 66] = [
    "Genesis",
    "Exodus",
    "Leviticus",
    "Numbers",
    "Deuteronomy",
    "Joshua",
    "Judges",
    "Ruth",
    "1 Samuel",
    "2 Samuel",
    "1 Kings",
    "2 Kings",
    "1 Chronicles",
    "2 Chronicles",
    "Ezra",
    "Nehemiah",
    "Esther",
    "Job",
    "Psalms",
    "Proverbs",
    "Ecclesiastes",
    "Song of Songs",
    "Isaiah",
    "Jeremiah",
    "Lamentations",
    "Ezekiel",
    "Daniel",
    "Hosea",
    "Joel",
    "Amos",
    "Obadiah",
    "Jonah",
    "Micah",
    "Nahum",
    "Habakkuk",
    "Zephaniah",
    "Haggai",
    "Zechariah",
    "Malachi",
    "Matthew",
    "Mark",
    "Luke",
    "John",
    "Acts",
    "Romans",
    "1 Corinthians",
    "2 Corinthians",
    "Galatians",
    "Ephesians",
    "Philippians",
    "Colossians",
    "1 Thessalonians",
    "2 Thessalonians",
    "1 Timothy",
    "2 Timothy",
    "Titus",
    "Philemon",
    "Hebrews",
    "James",
    "1 Peter",
    "2 Peter",
    "1 John",
    "2 John",
    "3 John",
    "Jude",
    "Revelation",
];

/// Accepted spellings after normalizing (lowercase, no spaces or periods, a leading
/// "I", "First" or "1st" written as "1"). The full name comes first.
const ALIASES: [&[&str]; 66] = [
    &["genesis", "gen", "ge", "gn"],
    &["exodus", "exod", "exo", "ex", "exd"],
    &["leviticus", "lev", "le", "lv"],
    &["numbers", "num", "nu", "nm", "nb"],
    &["deuteronomy", "deut", "deu", "dt", "de"],
    &["joshua", "josh", "jos", "jsh"],
    &["judges", "judg", "jdg", "jg", "jdgs"],
    &["ruth", "rut", "ru", "rth"],
    &["1samuel", "1sam", "1sa", "1sm", "1s"],
    &["2samuel", "2sam", "2sa", "2sm", "2s"],
    &["1kings", "1kgs", "1ki", "1kg", "1kin", "1k"],
    &["2kings", "2kgs", "2ki", "2kg", "2kin", "2k"],
    &["1chronicles", "1chr", "1ch", "1chron"],
    &["2chronicles", "2chr", "2ch", "2chron"],
    &["ezra", "ezr"],
    &["nehemiah", "neh", "ne"],
    &["esther", "esth", "est", "es"],
    &["job", "jb"],
    &["psalms", "psalm", "ps", "psa", "pss", "psm", "pslm"],
    &["proverbs", "prov", "pro", "prv", "pr"],
    &[
        "ecclesiastes",
        "eccl",
        "ecc",
        "eccles",
        "ec",
        "qoheleth",
        "qoh",
    ],
    &[
        "songofsongs",
        "songofsolomon",
        "song",
        "sos",
        "sg",
        "canticles",
        "canticleofcanticles",
        "cant",
    ],
    &["isaiah", "isa", "is"],
    &["jeremiah", "jer", "je", "jr"],
    &["lamentations", "lam", "la"],
    &["ezekiel", "ezek", "eze", "ezk"],
    &["daniel", "dan", "da", "dn"],
    &["hosea", "hos", "ho"],
    &["joel", "jl", "joe"],
    &["amos", "am"],
    &["obadiah", "obad", "ob", "oba"],
    &["jonah", "jon", "jnh"],
    &["micah", "mic", "mc"],
    &["nahum", "nah", "na"],
    &["habakkuk", "hab", "hb"],
    &["zephaniah", "zeph", "zep", "zp"],
    &["haggai", "hag", "hg"],
    &["zechariah", "zech", "zec", "zc"],
    &["malachi", "mal", "ml"],
    &["matthew", "matt", "mat", "mt"],
    &["mark", "mrk", "mk", "mr"],
    &["luke", "luk", "lk"],
    &["john", "jhn", "jn", "joh"],
    &["acts", "act", "ac"],
    &["romans", "rom", "ro", "rm"],
    &["1corinthians", "1cor", "1co"],
    &["2corinthians", "2cor", "2co"],
    &["galatians", "gal", "ga"],
    &["ephesians", "eph", "ephes"],
    &["philippians", "phil", "php", "pp"],
    &["colossians", "col"],
    &["1thessalonians", "1thess", "1thes", "1th"],
    &["2thessalonians", "2thess", "2thes", "2th"],
    &["1timothy", "1tim", "1ti", "1tm"],
    &["2timothy", "2tim", "2ti", "2tm"],
    &["titus", "tit"],
    &["philemon", "phlm", "phm", "philem"],
    &["hebrews", "heb"],
    &["james", "jas", "jm"],
    &["1peter", "1pet", "1pe", "1pt", "1p"],
    &["2peter", "2pet", "2pe", "2pt", "2p"],
    &["1john", "1jn", "1jo", "1joh", "1jhn"],
    &["2john", "2jn", "2jo", "2joh", "2jhn"],
    &["3john", "3jn", "3jo", "3joh", "3jhn"],
    &["jude", "jd"],
    &[
        "revelation",
        "revelations",
        "rev",
        "re",
        "rv",
        "apocalypse",
        "apoc",
    ],
];

/// One of the 66 books of the Protestant canon: id 1 is Genesis, 39 Malachi, 66 Revelation.
///
/// Serializes as its OSIS identifier, such as `"Ps"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Book {
    id: u8,
}

impl Book {
    /// The book numbered `id` (1 to 66), if there is one.
    pub fn from_id(id: u8) -> Option<Book> {
        (1..=66).contains(&id).then_some(Book { id })
    }

    /// The book with this OSIS identifier, such as `"Ps"` or `"1Sam"`.
    pub fn from_osis(osis: &str) -> Option<Book> {
        OSIS.iter().position(|&o| o == osis).map(Book::at)
    }

    /// Every book, Genesis first.
    pub fn all() -> impl Iterator<Item = Book> {
        (1..=66).map(|id| Book { id })
    }

    /// The book's number, 1 (Genesis) to 66 (Revelation).
    pub fn id(self) -> u8 {
        self.id
    }

    /// The OSIS identifier, such as `"1Sam"`.
    pub fn osis(self) -> &'static str {
        OSIS[self.index()]
    }

    /// The short display name, such as `"1 Sam"`.
    pub fn short_name(self) -> &'static str {
        SHORT[self.index()]
    }

    /// The full English name, such as `"1 Samuel"`.
    pub fn name(self) -> &'static str {
        NAMES[self.index()]
    }

    /// True for Genesis through Malachi.
    pub fn is_old_testament(self) -> bool {
        self.id <= 39
    }

    /// True for the books with a single chapter: Obadiah, Philemon, 2 and 3 John, and Jude.
    pub(crate) fn is_one_chapter(self) -> bool {
        matches!(self.osis(), "Obad" | "Phlm" | "2John" | "3John" | "Jude")
    }

    /// Index into the per-book tables, 0 to 65.
    pub(crate) fn index(self) -> usize {
        usize::from(self.id - 1)
    }

    fn at(index: usize) -> Book {
        Book {
            id: index as u8 + 1,
        }
    }
}

impl Serialize for Book {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.osis())
    }
}

/// Lowercases ASCII letters, drops spaces and periods, and writes a leading ordinal word
/// ("I", "II", "III", "First", "1st", ...) as its digit: `"I Sam."` becomes `"1sam"`.
///
/// Book names are ASCII, so every non-ASCII byte becomes `?` and the key stays unmatched.
pub fn normalize_book_name(input: &str) -> String {
    let spaced: String = input
        .bytes()
        .map(|c| match c {
            b'.' | b'_' | b'\t' => ' ',
            c if c.is_ascii() => char::from(c.to_ascii_lowercase()),
            _ => '?',
        })
        .collect();
    let words: Vec<&str> = spaced.split(' ').filter(|w| !w.is_empty()).collect();
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        if i == 0 && words.len() > 1 {
            out.push_str(ordinal_digit(w));
        } else {
            out.push_str(w);
        }
    }
    out
}

/// "i", "first" and "1st" become "1" (and so on to 3); other words come back unchanged.
fn ordinal_digit(w: &str) -> &str {
    match w {
        "i" | "first" | "1st" => "1",
        "ii" | "second" | "2nd" => "2",
        "iii" | "third" | "3rd" => "3",
        _ => w,
    }
}

/// Reads a book name or abbreviation: `"Ps"`, `"Psalm"`, `"1 Sam"`, `"I Samuel"`,
/// `"Song of Solomon"`. An unambiguous start of a name also works (`"Deuter"`).
pub fn parse_book(input: &str) -> Result<Book, Error> {
    let key = normalize_book_name(input);
    let unknown = || Error::UnknownBook {
        input: input.to_string(),
    };
    if key.is_empty() {
        return Err(unknown());
    }
    if let Some(i) = ALIASES
        .iter()
        .position(|names| names.contains(&key.as_str()))
    {
        return Ok(Book::at(i));
    }
    // An unambiguous prefix of some spelling, of at least two letters.
    let letters = if matches!(key.as_bytes()[0], b'1'..=b'3') {
        key.len() - 1
    } else {
        key.len()
    };
    let found: Vec<usize> = if letters >= 2 {
        (0..66)
            .filter(|&i| ALIASES[i].iter().any(|a| a.starts_with(&key)))
            .collect()
    } else {
        Vec::new()
    };
    match found.as_slice() {
        [] => Err(unknown()),
        [i] => Ok(Book::at(*i)),
        many => Err(Error::AmbiguousBook {
            input: input.to_string(),
            candidates: many
                .iter()
                .map(|&i| NAMES[i])
                .collect::<Vec<_>>()
                .join(", "),
        }),
    }
}
