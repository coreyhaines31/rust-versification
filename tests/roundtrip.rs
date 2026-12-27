//! Exhaustive round trips: every verse in each system is mapped to another and back.

use versification::{Book, Loc, System, Table};

/// Maps every verse of `a` to `b` and back. Returns the first few problems: a target verse that
/// `b` does not have, or a verse that does not come back to itself.
fn round_trip_problems(t: &Table, a: System, b: System) -> Vec<String> {
    let mut problems = Vec::new();
    for book in Book::all().filter(|&bk| a.covers(bk) && b.covers(bk)) {
        for c in 1..=t.chapter_count(a, book) {
            for v in 1..=t.verse_count(a, book, c) {
                let at = Loc::new(c, v);
                for d in t.map_verse(book, at, a, b).into_iter().filter_map(|h| h.at) {
                    let name = format!(
                        "{a} {} {c}:{v} -> {b} {}:{}",
                        book.osis(),
                        d.chapter,
                        d.verse
                    );
                    if !t.exists(b, book, d) {
                        problems.push(format!("{name}, which {b} lacks"));
                    }
                    if !t.map_verse(book, d, b, a).iter().any(|g| g.at == Some(at)) {
                        problems.push(format!("{name} does not map back"));
                    }
                }
                if problems.len() >= 5 {
                    return problems;
                }
            }
        }
    }
    problems
}

fn assert_round_trips(pairs: &[(System, System)]) {
    let t = Table::new();
    for &(a, b) in pairs {
        assert_eq!(round_trip_problems(&t, a, b).join("\n"), "", "{a} -> {b}");
    }
}

#[test]
fn every_english_verse_round_trips_through_hebrew() {
    assert_round_trips(&[(System::Eng, System::Hebrew)]);
}

#[test]
fn every_hebrew_verse_round_trips_through_english() {
    assert_round_trips(&[(System::Hebrew, System::Eng)]);
}

#[test]
fn every_septuagint_verse_round_trips_through_english_and_hebrew() {
    assert_round_trips(&[
        (System::Lxx, System::Eng),
        (System::Eng, System::Lxx),
        (System::Lxx, System::Hebrew),
    ]);
}

#[test]
fn every_vulgate_verse_round_trips_through_english_and_the_septuagint() {
    assert_round_trips(&[
        (System::Vulgate, System::Eng),
        (System::Eng, System::Vulgate),
        (System::Vulgate, System::Lxx),
        (System::Hebrew, System::Vulgate),
    ]);
}

#[test]
fn every_byzantine_verse_round_trips_through_english() {
    assert_round_trips(&[(System::Byz, System::Eng), (System::Eng, System::Byz)]);
}

#[test]
fn english_totals_match_the_kjv() {
    let t = Table::new();
    let mut chapters = 0;
    let mut verses = 0;
    for book in Book::all() {
        let n = t.chapter_count(System::Eng, book);
        chapters += n;
        verses += (1..=n)
            .map(|c| t.verse_count(System::Eng, book, c))
            .sum::<u32>();
    }
    assert_eq!(chapters, 1189);
    assert_eq!(verses, 31102);
}
