//! Runs the built `versify` binary: what reaches stdout and stderr, and the exit status.

use std::process::{Command, Output};

fn versify(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_versify"))
        .args(args)
        .output()
        .expect("versify runs")
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

#[test]
fn a_mapping_prints_to_stdout_and_exits_0() {
    let o = versify(&["--from", "eng", "--to", "hebrew", "Ps 51:1"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(text(&o.stdout), "eng Ps 51:1 -> hebrew Ps 51:3\n");
    assert!(o.stderr.is_empty());
}

#[test]
fn no_equivalent_is_still_success() {
    let o = versify(&["--from", "lxx", "--to", "eng", "Ps 151:1"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(text(&o.stdout).starts_with("lxx Ps 151:1 -> eng (no equivalent)\n"));
}

#[test]
fn a_bad_reference_prints_to_stderr_and_exits_1() {
    let o = versify(&["--to", "hebrew", "Ps 51:99"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
    assert_eq!(
        text(&o.stderr),
        "error: bad reference \"Ps 51:99\": Psalms 51 has 19 verses in eng\n"
    );
}

#[test]
fn json_errors_go_to_stdout_and_exit_1() {
    let o = versify(&["--to", "hebrew", "--json", "Hezekiah 1:1"]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(
        text(&o.stdout),
        "{\"error\":{\"code\":\"unknown_book\",\"message\":\"unknown book \\\"Hezekiah\\\"\",\"input\":\"Hezekiah 1:1\"}}\n"
    );
    assert!(o.stderr.is_empty());
}

#[test]
fn usage_errors_print_to_stderr_and_exit_2() {
    for args in [
        &[][..],
        &["Ps 51:1"][..],
        &["--no-such-flag"][..],
        &["--to"][..],
        &["--list-systems", "Ps 51:1"][..],
    ] {
        let o = versify(args);
        assert_eq!(o.status.code(), Some(2), "{args:?}");
        assert!(o.stdout.is_empty(), "{args:?}");
        assert!(text(&o.stderr).starts_with("error: "), "{args:?}");
        assert!(
            text(&o.stderr).ends_with("For more information, try '--help'.\n"),
            "{args:?}"
        );
    }
}

#[test]
fn help_and_version_print_to_stdout_and_exit_0() {
    let help = versify(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(text(&help.stdout).starts_with(
        "Map Bible references between versification systems. References only: no verse text.\n\nUsage: versify [OPTIONS] [REFERENCE]...\n"
    ));
    let version = versify(&["--version"]);
    assert_eq!(version.status.code(), Some(0));
    assert_eq!(text(&version.stdout), "0.1.0\n");
}

/// `tests/fixtures/differences.txt` is the Blood version's `versify --list-differences BOOK`
/// output for every book (blood-versification at 6c2cf94), so this pins every transcribed rule.
#[test]
fn list_differences_matches_the_blood_version_for_every_book() {
    let want = include_str!("fixtures/differences.txt");
    let mut got = String::new();
    for book in versification::Book::all() {
        let o = versify(&["--list-differences", book.osis()]);
        assert_eq!(o.status.code(), Some(0));
        got.push_str(text(&o.stdout));
    }
    assert!(
        got == want,
        "--list-differences output differs from the fixture"
    );
}
