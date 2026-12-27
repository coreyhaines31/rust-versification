use crate::{parse_book, Book, Error};
use serde::Serialize;

/// A chapter and verse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Loc {
    pub chapter: u32,
    pub verse: u32,
}

impl Loc {
    pub fn new(chapter: u32, verse: u32) -> Loc {
        Loc { chapter, verse }
    }
}

/// One verse or an inclusive range of verses in one book, as written. An `end.verse` of 0
/// means "through the end of chapter `end.chapter`", as in `"Joel 3"` or `"Gen 1-2"`; it is
/// filled in when the reference is resolved in a system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reference {
    pub book: Book,
    pub start: Loc,
    pub end: Loc,
}

/// The largest chapter or verse number the parser accepts.
const MAX_NUMBER: u32 = 999;

/// One token of the chapter-and-verse part of a reference.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Token {
    Number(u32),
    Colon,
    Dash,
}

/// Reads a reference: a book name or abbreviation, then `C`, `C:V`, `C:V-W`, `C:V-D:W` or
/// `C-D`. A period also separates chapter and verse (`"Ps 51.1"`), and an en dash works as a
/// hyphen. In one-chapter books (Obadiah, Philemon, 2 and 3 John, Jude) a lone number is a
/// verse: `"Jude 3"` is Jude 1:3.
pub fn parse_reference(input: &str) -> Result<Reference, Error> {
    let bad = |reason: &str| Error::BadReference {
        input: input.to_string(),
        reason: reason.to_string(),
    };
    let replaced = input.replace('\u{2013}', "-");
    let text = replaced.trim_ascii();
    let bytes = text.as_bytes();
    // The book name runs to the first digit that follows a letter.
    let first_letter = bytes
        .iter()
        .position(u8::is_ascii_alphabetic)
        .ok_or_else(|| bad("it does not start with a book name"))?;
    let split = bytes[first_letter..]
        .iter()
        .position(u8::is_ascii_digit)
        .map_or(bytes.len(), |i| first_letter + i);
    let book = parse_book(text[..split].trim_ascii())?;
    if split == bytes.len() {
        return Err(bad("it has no chapter number"));
    }

    let spec = &bytes[split..];
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < spec.len() {
        match spec[i] {
            b'0'..=b'9' => {
                let mut n: u32 = 0;
                while i < spec.len() && spec[i].is_ascii_digit() {
                    if n > MAX_NUMBER {
                        return Err(bad("a number is too large"));
                    }
                    n = n * 10 + u32::from(spec[i] - b'0');
                    i += 1;
                }
                if n == 0 || n > MAX_NUMBER {
                    return Err(bad(
                        "chapter and verse numbers start at 1 and stay under 1000",
                    ));
                }
                tokens.push(Token::Number(n));
            }
            b':' | b'.' => {
                tokens.push(Token::Colon);
                i += 1;
            }
            b'-' => {
                tokens.push(Token::Dash);
                i += 1;
            }
            b' ' => i += 1,
            _ => return Err(bad("unexpected character after the book name")),
        }
    }

    use Token::{Colon, Dash, Number as N};
    let one_chapter = book.is_one_chapter();
    let (start, end) = match tokens.as_slice() {
        [N(v)] if one_chapter => (Loc::new(1, *v), Loc::new(1, *v)),
        [N(c)] => (Loc::new(*c, 1), Loc::new(*c, 0)),
        [N(v), Dash, N(w)] if one_chapter => (Loc::new(1, *v), Loc::new(1, *w)),
        [N(c), Dash, N(d)] => (Loc::new(*c, 1), Loc::new(*d, 0)),
        [N(c), Colon, N(v)] => (Loc::new(*c, *v), Loc::new(*c, *v)),
        [N(c), Colon, N(v), Dash, N(w)] => (Loc::new(*c, *v), Loc::new(*c, *w)),
        [N(c), Colon, N(v), Dash, N(d), Colon, N(w)] => (Loc::new(*c, *v), Loc::new(*d, *w)),
        _ => {
            return Err(bad(
                "expected C, C:V, C:V-W, C:V-D:W or C-D after the book name",
            ))
        }
    };
    if end.chapter < start.chapter
        || (end.chapter == start.chapter && end.verse != 0 && end.verse < start.verse)
    {
        return Err(bad("the range ends before it starts"));
    }
    Ok(Reference { book, start, end })
}

/// Writes a resolved range (no open end): `"Ps 51:1"`, `"Ps 51:1-3"`, `"Joel 2:28-3:5"`.
pub fn format_range(book: Book, start: Loc, end: Loc) -> String {
    let name = book.short_name();
    if start == end {
        format!("{name} {}:{}", start.chapter, start.verse)
    } else if start.chapter == end.chapter {
        format!("{name} {}:{}-{}", start.chapter, start.verse, end.verse)
    } else {
        format!(
            "{name} {}:{}-{}:{}",
            start.chapter, start.verse, end.chapter, end.verse
        )
    }
}

/// Writes a verse span within one chapter, without the book: `"51:3"` or `"51:3-5"`.
pub fn format_verses(chapter: u32, first: u32, last: u32) -> String {
    if first == last {
        format!("{chapter}:{first}")
    } else {
        format!("{chapter}:{first}-{last}")
    }
}
