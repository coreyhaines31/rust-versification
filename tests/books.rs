use versification::{parse_book, Book};

fn osis_of(input: &str) -> String {
    match parse_book(input) {
        Ok(b) => b.osis().to_string(),
        Err(e) => format!("error {}", e.code()),
    }
}

#[test]
fn common_names_and_abbreviations() {
    assert_eq!(osis_of("Ps"), "Ps");
    assert_eq!(osis_of("Psalm"), "Ps");
    assert_eq!(osis_of("psalms"), "Ps");
    assert_eq!(osis_of("Ps."), "Ps");
    assert_eq!(osis_of("Mal"), "Mal");
    assert_eq!(osis_of("Joel"), "Joel");
    assert_eq!(osis_of("Song of Solomon"), "Song");
    assert_eq!(osis_of("Song of Songs"), "Song");
    assert_eq!(osis_of("Qoh"), "Eccl");
    assert_eq!(osis_of("Rev"), "Rev");
}

#[test]
fn numbered_books_in_several_spellings() {
    assert_eq!(osis_of("1 Sam"), "1Sam");
    assert_eq!(osis_of("1Sam"), "1Sam");
    assert_eq!(osis_of("I Samuel"), "1Sam");
    assert_eq!(osis_of("First Samuel"), "1Sam");
    assert_eq!(osis_of("1st Sam."), "1Sam");
    assert_eq!(osis_of("II Kings"), "2Kgs");
    assert_eq!(osis_of("2 Kgs"), "2Kgs");
    assert_eq!(osis_of("III John"), "3John");
    assert_eq!(osis_of("1 Chron"), "1Chr");
}

#[test]
fn unambiguous_prefixes_work_and_ambiguous_ones_are_refused() {
    assert_eq!(osis_of("Deuter"), "Deut");
    assert_eq!(osis_of("Zephan"), "Zeph");
    assert_eq!(osis_of("Jo"), "error ambiguous_book");
    assert_eq!(osis_of("Phi"), "error ambiguous_book");
    assert_eq!(osis_of("Jud"), "error ambiguous_book");
    assert_eq!(
        parse_book("Jud").unwrap_err().to_string(),
        "ambiguous book \"Jud\": could be Judges, Jude"
    );
}

#[test]
fn unknown_books_are_refused() {
    assert_eq!(osis_of("Hezekiah"), "error unknown_book");
    assert_eq!(osis_of("Tobit"), "error unknown_book");
    assert_eq!(osis_of(""), "error unknown_book");
    assert_eq!(osis_of("4 Kings"), "error unknown_book");
    assert_eq!(osis_of("Psälm"), "error unknown_book");
}

#[test]
fn book_metadata() {
    let ps = Book::from_osis("Ps").unwrap();
    assert_eq!(ps.id(), 19);
    assert_eq!(ps.name(), "Psalms");
    assert_eq!(ps.short_name(), "Ps");
    assert!(ps.is_old_testament());
    let rev = Book::from_id(66).unwrap();
    assert_eq!(rev.osis(), "Rev");
    assert!(!rev.is_old_testament());
    assert!(Book::from_id(67).is_none());
    assert!(Book::from_id(0).is_none());
    assert_eq!(Book::all().count(), 66);
}
