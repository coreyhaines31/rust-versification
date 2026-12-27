//! English (KJV) chapter and verse counts.
//!
//! The counts live in `src/data/eng_counts.blood`, the same file the Blood version of this
//! library ships, byte for byte (see `src/data/NOTICE.md`). It is compiled into the library with
//! `include_str!` and its three number tables are read once, on first use, so the library needs
//! no data files at runtime.

use crate::Book;
use std::sync::LazyLock;

/// The bundled data file, exactly as committed.
pub(crate) const ENG_COUNTS_SOURCE: &str = include_str!("data/eng_counts.blood");

/// Chapters per book and verses per chapter, in English numbering.
pub(crate) struct EngCounts {
    /// Chapters in each of the 66 books, Genesis first.
    pub chapters: Vec<u32>,
    /// Index in `verses` of each book's first chapter.
    pub first: Vec<u32>,
    /// Verses in each chapter, all 1,189 chapters in order.
    pub verses: Vec<u32>,
}

pub(crate) static ENG: LazyLock<EngCounts> = LazyLock::new(|| parse(ENG_COUNTS_SOURCE));

/// Reads the numbers in `pub const NAME: [T; N] = [ ... ]`.
fn table(source: &str, name: &str) -> Vec<u32> {
    let head = format!("pub const {name}:");
    let at = source
        .find(&head)
        .unwrap_or_else(|| panic!("eng_counts.blood has no {name} table"));
    let rest = &source[at..];
    let open = rest.find("= [").expect("table opens with `= [`") + 3;
    let close = open + rest[open..].find(']').expect("table closes with `]`");
    rest[open..close]
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("table holds only numbers"))
        .collect()
}

fn parse(source: &str) -> EngCounts {
    let counts = EngCounts {
        chapters: table(source, "ENG_CHAPTERS"),
        first: table(source, "ENG_FIRST"),
        verses: table(source, "ENG_VERSES"),
    };
    assert_eq!(counts.chapters.len(), 66, "ENG_CHAPTERS has 66 books");
    assert_eq!(counts.first.len(), 66, "ENG_FIRST has 66 books");
    let mut next = 0;
    for (first, chapters) in counts.first.iter().zip(&counts.chapters) {
        assert_eq!(*first, next, "ENG_FIRST matches ENG_CHAPTERS");
        next += chapters;
    }
    assert_eq!(
        next as usize,
        counts.verses.len(),
        "ENG_VERSES has every chapter"
    );
    counts
}

/// Chapters in `book`, English numbering.
pub(crate) fn eng_chapters(book: Book) -> u32 {
    ENG.chapters[book.index()]
}

/// Verses in chapter `chapter` of `book`, English numbering; 0 when there is no such chapter.
pub(crate) fn eng_verses(book: Book, chapter: u32) -> u32 {
    if chapter == 0 || chapter > eng_chapters(book) {
        return 0;
    }
    ENG.verses[(ENG.first[book.index()] + chapter - 1) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_file_is_the_bundled_data_file() {
        let on_disk = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/data/eng_counts.blood"
        ))
        .unwrap();
        assert_eq!(ENG_COUNTS_SOURCE, on_disk);
    }

    #[test]
    fn tables_have_the_kjv_shape() {
        assert_eq!(ENG.chapters.iter().sum::<u32>(), 1189);
        assert_eq!(ENG.verses.len(), 1189);
        assert_eq!(ENG.verses.iter().sum::<u32>(), 31102);
        assert_eq!(ENG.verses[0], 31, "Genesis 1 has 31 verses");
        assert_eq!(
            *ENG.verses.last().unwrap(),
            21,
            "Revelation 22 has 21 verses"
        );
    }
}
