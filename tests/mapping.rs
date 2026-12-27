use versification::{map_reference, Book, Error, Mapping, SegmentKind, System, Table};

fn mapped(input: &str, from: &str, to: &str) -> Result<Mapping, Error> {
    map_reference(input, System::parse(from)?, System::parse(to)?)
}

/// The target summary, or `error CODE`.
fn target(input: &str, from: &str, to: &str) -> String {
    match mapped(input, from, to) {
        Ok(m) => m.target,
        Err(e) => format!("error {}", e.code()),
    }
}

fn verses_in(system: &str, osis: &str, chapter: u32) -> u32 {
    let s = System::parse(system).unwrap();
    let b = Book::from_osis(osis).unwrap();
    Table::new().verse_count(s, b, chapter)
}

fn chapters_in(system: &str, osis: &str) -> u32 {
    let s = System::parse(system).unwrap();
    let b = Book::from_osis(osis).unwrap();
    Table::new().chapter_count(s, b)
}

#[test]
fn psalm_superscriptions_hebrew_counts_the_title_as_verse_1_or_1_2() {
    assert_eq!(target("Ps 51:1", "eng", "hebrew"), "Ps 51:3");
    assert_eq!(target("Psalm 51:1-3", "eng", "hebrew"), "Ps 51:3-5");
    assert_eq!(target("Ps 3:1", "eng", "hebrew"), "Ps 3:2");
    assert_eq!(target("Ps 60:12", "eng", "hebrew"), "Ps 60:14");
    assert_eq!(target("Ps 23:1", "eng", "hebrew"), "Ps 23:1");
    assert_eq!(target("Ps 51", "eng", "hebrew"), "Ps 51:3-21");
    assert_eq!(target("Ps 51:3", "hebrew", "eng"), "Ps 51:1");
    let m = mapped("Ps 51:3", "eng", "org").unwrap();
    assert!(m.exact);
    assert_eq!(m.segments[0].kind, SegmentKind::Moved);
}

#[test]
fn a_hebrew_superscription_has_no_english_verse() {
    let m = mapped("Ps 51:1-3", "hebrew", "eng").unwrap();
    assert_eq!(m.target, "Ps 51:1");
    assert!(m.unmapped);
    assert!(!m.exact);
    assert_eq!(m.segments.len(), 2);
    assert_eq!(m.segments[0].source, "51:1-2");
    assert_eq!(m.segments[0].kind, SegmentKind::None);
    assert_eq!(m.segments[0].target, None);
    assert_eq!(m.segments[1].source, "51:3");
    assert_eq!(m.segments[1].target.as_deref(), Some("51:1"));
}

#[test]
fn psalm_13_two_english_verses_share_hebrew_13_6() {
    assert_eq!(target("Ps 13:1", "eng", "hebrew"), "Ps 13:2");
    let joined = mapped("Ps 13:5-6", "eng", "hebrew").unwrap();
    assert_eq!(joined.target, "Ps 13:6");
    assert!(joined.many_to_one);
    assert!(!joined.one_to_many);
    assert_eq!(joined.segments.len(), 1);
    assert_eq!(joined.segments[0].kind, SegmentKind::Partial);
    let split = mapped("Ps 13:6", "hebrew", "eng").unwrap();
    assert_eq!(split.target, "Ps 13:5-6");
    assert!(split.one_to_many);
}

#[test]
fn joel_english_2_28_32_is_hebrew_3_1_5_and_english_3_is_hebrew_4() {
    assert_eq!(target("Joel 2:28-32", "eng", "hebrew"), "Joel 3");
    assert_eq!(target("Joel 3:1-5", "hebrew", "eng"), "Joel 2:28-32");
    assert_eq!(target("Joel 3", "eng", "hebrew"), "Joel 4");
    assert_eq!(target("Joel 3:1", "eng", "hebrew"), "Joel 4:1");
    assert_eq!(target("Joel 4:21", "hebrew", "eng"), "Joel 3:21");
    assert_eq!(target("Joel 2:27", "eng", "hebrew"), "Joel 2:27");
    assert_eq!(target("Joel 2:20-32", "eng", "hebrew"), "Joel 2:20-27; 3");
    assert_eq!(
        target("Joel 2:30-3:2", "eng", "hebrew"),
        "Joel 3:3-5; 4:1-2"
    );
    assert_eq!(chapters_in("hebrew", "Joel"), 4);
    assert_eq!(verses_in("hebrew", "Joel", 2), 27);
    assert_eq!(verses_in("hebrew", "Joel", 3), 5);
}

#[test]
fn malachi_english_4_is_hebrew_3_19_24() {
    assert_eq!(target("Mal 4:1", "eng", "hebrew"), "Mal 3:19");
    assert_eq!(target("Mal 4", "eng", "hebrew"), "Mal 3:19-24");
    assert_eq!(target("Mal 3:19-24", "hebrew", "eng"), "Mal 4");
    assert_eq!(target("Mal 3:18", "hebrew", "eng"), "Mal 3:18");
    assert_eq!(target("Mal 4:1", "hebrew", "eng"), "error bad_reference");
    assert_eq!(chapters_in("hebrew", "Mal"), 3);
    assert_eq!(verses_in("hebrew", "Mal", 3), 24);
}

#[test]
fn chapter_breaks_that_move_between_english_and_hebrew() {
    assert_eq!(target("1 Sam 23:29", "eng", "hebrew"), "1 Sam 24:1");
    assert_eq!(target("1 Sam 24:1", "eng", "hebrew"), "1 Sam 24:2");
    assert_eq!(target("Gen 31:55", "eng", "hebrew"), "Gen 32:1");
    assert_eq!(target("Exod 8:1", "eng", "hebrew"), "Exod 7:26");
    assert_eq!(target("Exod 22:1", "eng", "hebrew"), "Exod 21:37");
    assert_eq!(target("Lev 6:8", "eng", "hebrew"), "Lev 6:1");
    assert_eq!(target("Num 16:36", "eng", "hebrew"), "Num 17:1");
    assert_eq!(target("Deut 29:1", "eng", "hebrew"), "Deut 28:69");
    assert_eq!(target("1 Kgs 4:21", "eng", "hebrew"), "1 Kgs 5:1");
    assert_eq!(target("1 Chr 6:16", "eng", "hebrew"), "1 Chr 6:1");
    assert_eq!(target("Job 41:1", "eng", "hebrew"), "Job 40:25");
    assert_eq!(target("Eccl 5:1", "eng", "hebrew"), "Eccl 4:17");
    assert_eq!(target("Song 6:13", "eng", "hebrew"), "Song 7:1");
    assert_eq!(target("Isa 9:2", "eng", "hebrew"), "Isa 9:1");
    assert_eq!(target("Dan 4:1", "eng", "hebrew"), "Dan 3:31");
    assert_eq!(target("Hos 11:12", "eng", "hebrew"), "Hos 12:1");
    assert_eq!(target("Jonah 1:17", "eng", "hebrew"), "Jonah 2:1");
    assert_eq!(target("Nah 1:15", "eng", "hebrew"), "Nah 2:1");
    assert_eq!(target("Zech 2:1", "eng", "hebrew"), "Zech 2:5");
    assert_eq!(target("Zech 2:5", "hebrew", "eng"), "Zech 2:1");
}

#[test]
fn derived_hebrew_chapter_lengths_match_bhs() {
    assert_eq!(verses_in("hebrew", "Gen", 32), 33);
    assert_eq!(verses_in("hebrew", "Exod", 7), 29);
    assert_eq!(verses_in("hebrew", "Exod", 21), 37);
    assert_eq!(verses_in("hebrew", "Lev", 5), 26);
    assert_eq!(verses_in("hebrew", "Num", 17), 28);
    assert_eq!(verses_in("hebrew", "Neh", 7), 72);
    assert_eq!(verses_in("hebrew", "1Kgs", 22), 54);
    assert_eq!(verses_in("hebrew", "1Chr", 6), 66);
    assert_eq!(verses_in("hebrew", "Dan", 3), 33);
    assert_eq!(verses_in("hebrew", "Ps", 3), 9);
    assert_eq!(verses_in("hebrew", "Ps", 13), 6);
    assert_eq!(verses_in("hebrew", "Ps", 18), 51);
    assert_eq!(verses_in("hebrew", "Ps", 119), 176);
    assert_eq!(verses_in("eng", "Ps", 119), 176);
}

#[test]
fn split_verses_map_one_to_many() {
    let m = mapped("1 Sam 20:42", "eng", "hebrew").unwrap();
    assert_eq!(m.target, "1 Sam 20:42; 21:1");
    assert!(m.one_to_many);
    assert!(!m.exact);
    assert_eq!(target("Num 26:1", "eng", "hebrew"), "Num 25:19; 26:1");
    assert_eq!(target("Isa 64:1", "eng", "hebrew"), "Isa 63:19");
    assert_eq!(target("Isa 63:19", "hebrew", "eng"), "Isa 63:19; 64:1");
}

#[test]
fn a_verse_missing_from_the_hebrew_is_reported_not_invented() {
    let m = mapped("Neh 7:68", "eng", "hebrew").unwrap();
    assert!(m.unmapped);
    assert!(m.uncertain);
    assert_eq!(m.target, "");
    assert_eq!(target("Neh 7:69", "eng", "hebrew"), "Neh 7:68");
}

#[test]
fn septuagint_psalm_numbers() {
    assert_eq!(target("Ps 51:1", "eng", "lxx"), "Ps 50:3");
    assert_eq!(target("Ps 23:1", "eng", "lxx"), "Ps 22:1");
    assert_eq!(target("Ps 10:1", "eng", "lxx"), "Ps 9:22");
    assert_eq!(target("Ps 115:1", "eng", "lxx"), "Ps 113:9");
    assert_eq!(target("Ps 116:10", "eng", "lxx"), "Ps 115:1");
    assert_eq!(target("Ps 147:12", "eng", "lxx"), "Ps 147:1");
    assert_eq!(target("Ps 148:1", "eng", "lxx"), "Ps 148:1");
    assert_eq!(target("Ps 9:22", "lxx", "hebrew"), "Ps 10:1");
    assert_eq!(target("Ps 9", "lxx", "eng"), "Ps 9-10");
    assert!(mapped("Ps 151:1", "lxx", "eng").unwrap().unmapped);
    assert_eq!(chapters_in("lxx", "Ps"), 151);
    assert_eq!(verses_in("lxx", "Ps", 9), 39);
    assert_eq!(verses_in("lxx", "Ps", 113), 26);
    assert_eq!(verses_in("lxx", "Ps", 147), 9);
}

#[test]
fn septuagint_and_vulgate_daniel_3_additions() {
    assert_eq!(target("Dan 3:24", "eng", "lxx"), "Dan 3:91");
    assert_eq!(target("Dan 4:1", "eng", "lxx"), "Dan 3:98");
    assert_eq!(target("Dan 3:24", "eng", "vulgate"), "Dan 3:91");
    assert_eq!(target("Dan 4:1-3", "eng", "vulgate"), "Dan 3:98-100");
    assert_eq!(target("Dan 4:4", "eng", "vulgate"), "Dan 4:1");
    assert!(mapped("Dan 3:50", "vulgate", "eng").unwrap().unmapped);
    assert!(mapped("Dan 13:1", "vulgate", "eng").unwrap().unmapped);
    assert_eq!(chapters_in("vulgate", "Dan"), 14);
    assert_eq!(verses_in("vulgate", "Dan", 3), 100);
}

#[test]
fn vulgate_follows_english_in_joel_and_malachi_and_greek_in_psalms() {
    assert_eq!(target("Joel 2:28", "eng", "vulgate"), "Joel 2:28");
    assert_eq!(target("Joel 3:1", "hebrew", "vulgate"), "Joel 2:28");
    assert_eq!(target("Mal 4:1", "eng", "vulgate"), "Mal 4:1");
    assert_eq!(target("Mal 3:19", "hebrew", "vulgate"), "Mal 4:1");
    assert_eq!(target("Ps 51:1", "eng", "vulgate"), "Ps 50:3");
    assert_eq!(target("Ps 50:3", "vulgate", "lxx"), "Ps 50:3");
    assert_eq!(target("Jonah 1:17", "eng", "vulgate"), "Jonah 2:1");
    assert_eq!(target("Rev 13:1", "eng", "vulgate"), "Rev 12:18; 13:1");
    assert_eq!(target("Ps 151:1", "lxx", "vulgate"), "");
    assert_eq!(chapters_in("vulgate", "Ps"), 150);
}

#[test]
fn romans_doxology_in_the_byzantine_text() {
    assert_eq!(target("Rom 16:25-27", "eng", "byz"), "Rom 14:24-26");
    assert_eq!(target("Rom 14:24", "byz", "eng"), "Rom 16:25");
    assert_eq!(target("Rom 16:24", "eng", "byz"), "Rom 16:24");
    assert_eq!(target("Rom 16:25", "byz", "eng"), "error bad_reference");
    assert_eq!(verses_in("byz", "Rom", 14), 26);
    assert_eq!(verses_in("byz", "Rom", 16), 24);
}

#[test]
fn books_whose_numbering_is_not_fully_encoded_are_marked_uncertain() {
    let m = mapped("Jer 30:1", "eng", "lxx").unwrap();
    assert!(m.uncertain);
    assert!(!m.exact);
    assert!(m.segments[0].note.contains("Jeremiah"));
    assert!(!mapped("Gen 1:1", "eng", "lxx").unwrap().uncertain);
}

#[test]
fn systems_that_do_not_number_a_book_are_refused() {
    assert_eq!(target("John 3:16", "eng", "hebrew"), "error not_in_system");
    assert_eq!(target("Gen 1:1", "eng", "byz"), "error not_in_system");
    assert_eq!(target("Gen 1:1", "byz", "eng"), "error not_in_system");
    assert_eq!(target("John 3:16", "eng", "vulgate"), "John 3:16");
}

#[test]
fn unknown_books_unknown_systems_and_missing_verses_are_refused() {
    assert_eq!(
        target("Hezekiah 1:1", "eng", "hebrew"),
        "error unknown_book"
    );
    assert_eq!(target("Ps 51:1", "eng", "klingon"), "error unknown_system");
    assert_eq!(target("Ps 51:20", "eng", "hebrew"), "error bad_reference");
    assert_eq!(target("Ps 151:1", "eng", "lxx"), "error bad_reference");
    assert_eq!(target("Joel 4:1", "eng", "hebrew"), "error bad_reference");
    assert_eq!(target("Joel 2:28", "hebrew", "eng"), "error bad_reference");
    assert_eq!(target("Ps 51:1-30", "eng", "hebrew"), "error bad_reference");
    assert_eq!(target("Ps", "eng", "hebrew"), "error bad_reference");
}

#[test]
fn refusals_name_the_counts_in_the_system() {
    let message =
        |input: &str, from: &str, to: &str| mapped(input, from, to).unwrap_err().to_string();
    assert_eq!(
        message("Ps 151:1", "eng", "lxx"),
        "bad reference \"Ps 151\": Psalms has 150 chapters in eng"
    );
    assert_eq!(
        message("Ps 51:99", "eng", "hebrew"),
        "bad reference \"Ps 51:99\": Psalms 51 has 19 verses in eng"
    );
    assert_eq!(
        message("John 3:16", "eng", "hebrew"),
        "John is not numbered in the hebrew system"
    );
}

#[test]
fn system_names_and_aliases() {
    assert_eq!(System::parse("org").unwrap(), System::Hebrew);
    assert_eq!(System::parse(" LXX ").unwrap(), System::Lxx);
    assert_eq!("Vulg".parse::<System>().unwrap(), System::Vulgate);
    assert_eq!(System::parse("rp").unwrap(), System::Byz);
    assert_eq!(System::Hebrew.to_string(), "hebrew");
    assert_eq!(
        System::ALL.map(System::id),
        ["eng", "hebrew", "lxx", "vulgate", "byz"]
    );
    assert_eq!(
        System::parse("klingon").unwrap_err().to_string(),
        "unknown system \"klingon\" (try eng, hebrew, lxx, vulgate or byz)"
    );
}
