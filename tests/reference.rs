use versification::parse_reference;

fn parsed(input: &str) -> String {
    match parse_reference(input) {
        Ok(r) => format!(
            "{} {}:{}-{}:{}",
            r.book.osis(),
            r.start.chapter,
            r.start.verse,
            r.end.chapter,
            r.end.verse
        ),
        Err(e) => format!("error {}", e.code()),
    }
}

#[test]
fn verse_range_and_cross_chapter_forms() {
    assert_eq!(parsed("Ps 51:1"), "Ps 51:1-51:1");
    assert_eq!(parsed("Psalm 51:1-3"), "Ps 51:1-51:3");
    assert_eq!(parsed("Joel 2:28-32"), "Joel 2:28-2:32");
    assert_eq!(parsed("Joel 2:28-3:2"), "Joel 2:28-3:2");
    assert_eq!(parsed("1 Sam 23:29"), "1Sam 23:29-23:29");
    assert_eq!(parsed("Mal 4:1"), "Mal 4:1-4:1");
    assert_eq!(parsed("Ps 51.1"), "Ps 51:1-51:1");
    assert_eq!(parsed("ps51:1"), "Ps 51:1-51:1");
    assert_eq!(parsed("  Ps 51 : 1 - 3 "), "Ps 51:1-51:3");
    assert_eq!(parsed("Ps 51:1\u{2013}3"), "Ps 51:1-51:3");
}

#[test]
fn whole_chapters_leave_the_end_open() {
    assert_eq!(parsed("Joel 3"), "Joel 3:1-3:0");
    assert_eq!(parsed("Gen 1-2"), "Gen 1:1-2:0");
}

#[test]
fn one_chapter_books_read_a_lone_number_as_a_verse() {
    assert_eq!(parsed("Jude 3"), "Jude 1:3-1:3");
    assert_eq!(parsed("3 John 14"), "3John 1:14-1:14");
    assert_eq!(parsed("Obad 1-4"), "Obad 1:1-1:4");
    assert_eq!(parsed("Phlm 1:6"), "Phlm 1:6-1:6");
}

#[test]
fn malformed_references_are_refused() {
    assert_eq!(parsed("Ps"), "error bad_reference");
    assert_eq!(parsed("51:1"), "error bad_reference");
    assert_eq!(parsed(""), "error bad_reference");
    assert_eq!(parsed("Ps 51:3-1"), "error bad_reference");
    assert_eq!(parsed("Ps 3-2"), "error bad_reference");
    assert_eq!(parsed("Ps 0:1"), "error bad_reference");
    assert_eq!(parsed("Ps 51:0"), "error bad_reference");
    assert_eq!(parsed("Ps 51:1a"), "error bad_reference");
    assert_eq!(parsed("Ps 51::1"), "error bad_reference");
    assert_eq!(parsed("Ps 51:1-"), "error bad_reference");
    assert_eq!(parsed("Ps 51:1,3"), "error bad_reference");
    assert_eq!(parsed("Ps 99999999999999999999:1"), "error bad_reference");
    assert_eq!(parsed("Ps 1000:1"), "error bad_reference");
}

#[test]
fn malformed_references_say_why() {
    let reason = |input: &str| parse_reference(input).unwrap_err().to_string();
    assert_eq!(
        reason("Ps"),
        "bad reference \"Ps\": it has no chapter number"
    );
    assert_eq!(
        reason("51:1"),
        "bad reference \"51:1\": it does not start with a book name"
    );
    assert_eq!(
        reason("Ps 1000:1"),
        "bad reference \"Ps 1000:1\": chapter and verse numbers start at 1 and stay under 1000"
    );
    assert_eq!(
        reason("Ps 10000:1"),
        "bad reference \"Ps 10000:1\": a number is too large"
    );
    assert_eq!(
        reason("Ps 51:3-1"),
        "bad reference \"Ps 51:3-1\": the range ends before it starts"
    );
}

#[test]
fn unknown_books_are_refused_before_the_numbers() {
    assert_eq!(parsed("Hezekiah 1:1"), "error unknown_book");
    assert_eq!(parsed("Jo 1:1"), "error ambiguous_book");
}
