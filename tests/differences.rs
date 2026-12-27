use versification::{Book, Difference, DifferenceKind, Table};

fn differences_of(osis: &str) -> Vec<Difference> {
    Table::new().differences(Book::from_osis(osis).unwrap())
}

fn line(d: &Difference) -> String {
    format!(
        "{}: {} {} | {} {}",
        d.kind.as_str(),
        d.from,
        d.source.as_deref().unwrap_or("-"),
        d.to,
        d.target.as_deref().unwrap_or("-")
    )
}

#[test]
fn joel_lists_its_two_hebrew_chapter_moves() {
    let ds = differences_of("Joel");
    assert_eq!(ds.len(), 2);
    assert_eq!(line(&ds[0]), "moved: eng Joel 2:28-32 | hebrew Joel 3:1-5");
    assert_eq!(line(&ds[1]), "moved: eng Joel 3:1-21 | hebrew Joel 4:1-21");
}

#[test]
fn psalms_lists_superscriptions_with_filled_in_verse_ranges_and_the_greek_numbering() {
    let lines: Vec<String> = differences_of("Ps").iter().map(line).collect();
    let has = |l: &str| lines.iter().any(|x| x == l);
    assert!(has("extra: eng - | hebrew Ps 51:1-2"));
    assert!(has("moved: eng Ps 51:1-19 | hebrew Ps 51:3-21"));
    assert!(has("partial: eng Ps 13:5-6 | hebrew Ps 13:6"));
    assert!(has("moved: hebrew Ps 11-113 | lxx Ps 10-112"));
    assert!(has("moved: hebrew Ps 10:1-18 | lxx Ps 9:22-39"));
    assert!(has("absent: lxx Ps 151:1-7 | vulgate -"));
    // 62 superscription Psalms, two rules each, plus Psalm 13's three.
    assert_eq!(lines.len(), 62 * 2 + 3 + 10 + 1);
}

#[test]
fn books_with_unencoded_differences_say_so() {
    let ds = differences_of("Jer");
    let gaps: Vec<&str> = ds
        .iter()
        .filter(|d| d.kind == DifferenceKind::NotEncoded)
        .map(|d| d.to.id())
        .collect();
    assert_eq!(gaps, ["lxx"]);
    assert_eq!(ds.len(), 3);
}

#[test]
fn a_book_without_known_differences_lists_none() {
    assert!(differences_of("Ruth").is_empty());
    assert!(differences_of("Mark").is_empty());
}

#[test]
fn differences_serialize_with_ids_and_nulls() {
    let ds = differences_of("Neh");
    let absent = ds
        .iter()
        .find(|d| d.kind == DifferenceKind::Absent)
        .unwrap();
    assert_eq!(
        serde_json::to_string(absent).unwrap(),
        r#"{"book":"Neh","from":"eng","to":"hebrew","source":"Neh 7:68","target":null,"kind":"absent","uncertain":true,"note":"English 7:68 is absent from most Hebrew manuscripts"}"#
    );
}
