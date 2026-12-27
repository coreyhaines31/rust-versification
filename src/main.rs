//! `versify`: map Bible references between versification systems. References only: no verse
//! text.

mod args;

use args::{Args, Stop};
use serde::Serialize;
use std::fmt::Write as _;
use std::io::Write;
use std::process::ExitCode;
use versification::{parse_book, parse_reference, Difference, DifferenceKind, Error, Mapping};
use versification::{SegmentKind, System, Table};

/// What a run printed and how it ends.
#[derive(Debug, Default, PartialEq, Eq)]
struct Outcome {
    stdout: String,
    stderr: String,
    code: u8,
}

impl Outcome {
    fn ok(stdout: String) -> Outcome {
        Outcome {
            stdout,
            ..Outcome::default()
        }
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'static str,
    message: String,
    input: &'a str,
}

#[derive(Serialize)]
struct ErrorOut<'a> {
    error: ErrorBody<'a>,
}

#[derive(Serialize)]
struct SystemOut {
    id: &'static str,
    aliases: &'static [&'static str],
    title: &'static str,
}

fn to_json<T: Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).expect("output types always serialize")
}

fn usage(message: &str) -> Outcome {
    Outcome {
        stderr: format!("error: {message}\n\nFor more information, try '--help'.\n"),
        code: 2,
        ..Outcome::default()
    }
}

fn error_json(e: &Error, input: &str) -> String {
    to_json(&ErrorOut {
        error: ErrorBody {
            code: e.code(),
            message: e.message(),
            input,
        },
    })
}

fn input_error(e: &Error, input: &str, json: bool) -> Outcome {
    if json {
        Outcome {
            stdout: format!("{}\n", error_json(e, input)),
            code: 1,
            ..Outcome::default()
        }
    } else {
        Outcome {
            stderr: format!("error: {e}\n"),
            code: 1,
            ..Outcome::default()
        }
    }
}

/// Reads a system name, or the outcome that reports why it could not be read.
fn system_or_error(name: &str, json: bool) -> Result<System, Outcome> {
    System::parse(name).map_err(|e| input_error(&e, name, json))
}

/// Runs the command for parsed arguments without touching the terminal.
fn run(a: Args) -> Outcome {
    let modes = [
        a.list_systems,
        a.list_differences.is_some(),
        !a.refs.is_empty(),
    ]
    .into_iter()
    .filter(|&m| m)
    .count();
    if modes == 0 {
        return usage("give references to map, --list-differences BOOK, or --list-systems");
    }
    if modes > 1 {
        return usage("use only one of: references, --list-differences, --list-systems");
    }
    if a.list_systems {
        return list_systems(a.json);
    }
    if let Some(book) = &a.list_differences {
        return list_differences(book, a.from.as_deref(), a.to.as_deref(), a.json);
    }
    let Some(to) = &a.to else {
        return usage("--to SYSTEM is required when mapping references");
    };
    map_all(&a.refs, a.from.as_deref().unwrap_or("eng"), to, a.json)
}

fn list_systems(json: bool) -> Outcome {
    if json {
        let rows: Vec<SystemOut> = System::ALL
            .into_iter()
            .map(|s| SystemOut {
                id: s.id(),
                aliases: s.aliases(),
                title: s.title(),
            })
            .collect();
        return Outcome::ok(format!("{}\n", to_json(&rows)));
    }
    let mut text = String::new();
    for s in System::ALL {
        let _ = writeln!(
            text,
            "{}\t{}\t{}",
            s.id(),
            s.aliases().join(", "),
            s.title()
        );
    }
    Outcome::ok(text)
}

fn list_differences(book_name: &str, from: Option<&str>, to: Option<&str>, json: bool) -> Outcome {
    let book = match parse_book(book_name) {
        Ok(b) => b,
        Err(e) => return input_error(&e, book_name, json),
    };
    let mut only = Vec::new();
    for name in [from, to].into_iter().flatten() {
        match system_or_error(name, json) {
            Ok(s) => only.push(s),
            Err(o) => return o,
        }
    }
    let kept: Vec<Difference> = Table::new()
        .differences(book)
        .into_iter()
        .filter(|d| only.is_empty() || only.contains(&d.from) || only.contains(&d.to))
        .collect();
    if json {
        return Outcome::ok(format!("{}\n", to_json(&kept)));
    }
    let plural = if kept.len() == 1 { "" } else { "s" };
    let mut text = format!(
        "{}: {} known numbering difference{plural}\n",
        book.name(),
        kept.len()
    );
    for d in &kept {
        let source = d.source.as_deref().unwrap_or("");
        let target = d.target.as_deref().unwrap_or("");
        let head = match d.kind {
            DifferenceKind::Absent => format!("{} {source}: no {} equivalent", d.from, d.to),
            DifferenceKind::Extra => format!("{} {target}: no {} equivalent", d.to, d.from),
            DifferenceKind::NotEncoded => format!("{}: not fully encoded", d.to),
            DifferenceKind::Partial => {
                format!("{} {source} ~ {} {target} (partial)", d.from, d.to)
            }
            DifferenceKind::Moved => format!("{} {source} = {} {target}", d.from, d.to),
        };
        let flag = if d.uncertain { " (uncertain)" } else { "" };
        text.push_str(&format!("{head}{flag}\n    {}\n", d.note));
    }
    Outcome::ok(text)
}

fn map_all(refs: &[String], from_name: &str, to_name: &str, json: bool) -> Outcome {
    let from = match system_or_error(from_name, json) {
        Ok(s) => s,
        Err(o) => return o,
    };
    let to = match system_or_error(to_name, json) {
        Ok(s) => s,
        Err(o) => return o,
    };
    let table = Table::new();
    let mut o = Outcome::default();
    let mut items = Vec::new();
    for input in refs {
        match parse_reference(input).and_then(|r| table.map(&r, from, to)) {
            Ok(m) => {
                items.push(to_json(&m));
                o.stdout.push_str(&describe(&m));
            }
            Err(e) => {
                o.code = 1;
                items.push(error_json(&e, input));
                o.stderr.push_str(&format!("error: {e}\n"));
            }
        }
    }
    if json {
        let body = if items.len() == 1 {
            items.remove(0)
        } else {
            format!("[{}]", items.join(","))
        };
        o.stdout = format!("{body}\n");
        o.stderr.clear();
    }
    o
}

/// The text form of one mapping: a summary line, then a line per segment unless it is exact.
fn describe(m: &Mapping) -> String {
    let target = if m.target.is_empty() {
        "(no equivalent)"
    } else {
        &m.target
    };
    let mut flags = Vec::new();
    if m.one_to_many {
        flags.push("one-to-many");
    }
    if m.many_to_one {
        flags.push("many-to-one");
    }
    if m.unmapped && !m.target.is_empty() {
        flags.push("partly without equivalent");
    }
    if m.uncertain {
        flags.push("uncertain");
    }
    let mut text = format!("{} {} -> {} {target}", m.from, m.source, m.to);
    if !flags.is_empty() {
        text.push_str(&format!("  [{}]", flags.join(", ")));
    }
    text.push('\n');
    if m.exact {
        return text;
    }
    for s in &m.segments {
        if s.kind != SegmentKind::Same || s.uncertain {
            let dst = s.target.as_deref().unwrap_or("-");
            let note = if s.note.is_empty() {
                String::new()
            } else {
                format!(": {}", s.note)
            };
            text.push_str(&format!(
                "  {} -> {dst}  {}{note}\n",
                s.source,
                s.kind.as_str()
            ));
        }
    }
    text
}

/// Parses the arguments after the program name and runs, or reports why parsing stopped.
fn versify<I, S>(args: I) -> Outcome
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    match args::parse(args) {
        Ok(a) => run(a),
        Err(Stop::Help) => Outcome::ok(args::HELP.to_string()),
        Err(Stop::Version) => Outcome::ok(format!("{}\n", args::VERSION)),
        Err(Stop::Usage(stderr)) => Outcome {
            stderr,
            code: 2,
            ..Outcome::default()
        },
    }
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned());
    let o = versify(args);
    if !o.stdout.is_empty() {
        let mut out = std::io::stdout().lock();
        if out
            .write_all(o.stdout.as_bytes())
            .and_then(|()| out.flush())
            .is_err()
        {
            return ExitCode::from(1);
        }
    }
    if !o.stderr.is_empty() {
        let _ = writeln!(std::io::stderr(), "{}", o.stderr.trim_end());
    }
    ExitCode::from(o.code)
}

#[cfg(test)]
mod tests {
    use super::versify;

    #[test]
    fn maps_a_reference_to_text() {
        let o = versify(["--from", "eng", "--to", "hebrew", "Ps 51:1"]);
        assert_eq!(o.code, 0);
        assert_eq!(o.stdout, "eng Ps 51:1 -> hebrew Ps 51:3\n");
        assert_eq!(o.stderr, "");
    }

    #[test]
    fn from_defaults_to_eng_and_org_means_hebrew() {
        let o = versify(["--to", "org", "Joel 2:28-32"]);
        assert_eq!(o.stdout, "eng Joel 2:28-32 -> hebrew Joel 3\n");
    }

    #[test]
    fn maps_hebrew_joel_3_back_to_english() {
        let o = versify(["--from", "hebrew", "--to", "eng", "Joel 3:1-5"]);
        assert_eq!(o.stdout, "hebrew Joel 3:1-5 -> eng Joel 2:28-32\n");
    }

    #[test]
    fn inexact_mappings_explain_each_segment() {
        let o = versify(["--from", "eng", "--to", "hebrew", "1 Sam 20:42"]);
        assert_eq!(o.code, 0);
        assert!(o
            .stdout
            .starts_with("eng 1 Sam 20:42 -> hebrew 1 Sam 20:42; 21:1  [one-to-many]\n"));
        assert!(o.stdout.contains("  20:42 -> 21:1  partial: "));
    }

    #[test]
    fn a_superscription_reads_as_partly_without_equivalent() {
        let o = versify(["--from", "hebrew", "--to", "eng", "Ps 51:1-3"]);
        assert_eq!(
            o.stdout,
            "hebrew Ps 51:1-3 -> eng Ps 51:1  [partly without equivalent]\n  51:1-2 -> -  none: superscription (title); English prints it as an unnumbered heading\n  51:3 -> 51:1  moved: Hebrew numbers the superscription as verses 1-2; English prints it as an unnumbered heading\n"
        );
        let none = versify(["--from", "lxx", "--to", "eng", "Ps 151:1"]);
        assert!(none
            .stdout
            .starts_with("lxx Ps 151:1 -> eng (no equivalent)\n"));
    }

    #[test]
    fn json_output_for_one_reference_is_an_object() {
        let o = versify(["--to", "hebrew", "--json", "Mal 4:1"]);
        assert_eq!(o.code, 0);
        let v: serde_json::Value = serde_json::from_str(o.stdout.trim()).unwrap();
        assert_eq!(v["target"], "Mal 3:19");
        assert_eq!(v["from"], "eng");
        assert_eq!(v["exact"], true);
    }

    #[test]
    fn json_output_has_the_documented_shape() {
        let o = versify(["--from", "eng", "--to", "hebrew", "--json", "Ps 51:1"]);
        assert_eq!(
            o.stdout,
            r#"{"from":"eng","to":"hebrew","book":"Ps","source":"Ps 51:1","target":"Ps 51:3","exact":true,"one_to_many":false,"many_to_one":false,"uncertain":false,"unmapped":false,"segments":[{"source":"51:1","target":"51:3","source_start":{"chapter":51,"verse":1},"source_end":{"chapter":51,"verse":1},"target_start":{"chapter":51,"verse":3},"target_end":{"chapter":51,"verse":3},"kind":"moved","uncertain":false,"note":"Hebrew numbers the superscription as verses 1-2; English prints it as an unnumbered heading"}]}"#
                .to_string()
                + "\n"
        );
    }

    #[test]
    fn json_output_for_several_references_is_an_array_errors_included() {
        let o = versify(["--to", "hebrew", "--json", "Ps 51:1", "Hezekiah 3:1"]);
        assert_eq!(o.code, 1);
        assert_eq!(o.stderr, "");
        assert!(o.stdout.starts_with("[{"));
        assert!(o.stdout.contains(r#"{"error":{"code":"unknown_book","message":"unknown book \"Hezekiah\"","input":"Hezekiah 3:1"}}"#));
    }

    #[test]
    fn lists_differences_for_a_book() {
        let o = versify(["--list-differences", "Mal"]);
        assert_eq!(o.code, 0);
        assert!(o.stdout.starts_with(
            "Malachi: 3 known numbering differences\neng Mal 4:1-6 = hebrew Mal 3:19-24\n"
        ));
        let lxx_only = versify(["--list-differences", "Mal", "--to", "lxx"]);
        assert!(lxx_only
            .stdout
            .starts_with("Malachi: 2 known numbering differences\n"));
        let one = versify(["--list-differences", "Rom"]);
        assert!(one
            .stdout
            .starts_with("Romans: 1 known numbering difference\n"));
    }

    #[test]
    fn lists_systems() {
        let o = versify(["--list-systems"]);
        assert!(o.stdout.starts_with("eng\t"));
        assert_eq!(o.stdout.lines().count(), 5);
    }

    #[test]
    fn bad_input_exits_1() {
        let unknown = versify(["--to", "hebrew", "Hezekiah 3:1"]);
        assert_eq!(unknown.code, 1);
        assert_eq!(unknown.stdout, "");
        assert_eq!(unknown.stderr, "error: unknown book \"Hezekiah\"\n");
        assert_eq!(versify(["--to", "hebrew", "Ps 51:99"]).code, 1);
        assert_eq!(versify(["--to", "hebrew", "John 3:16"]).code, 1);
        assert_eq!(versify(["--to", "klingon", "Ps 1:1"]).code, 1);
        assert_eq!(versify(["--list-differences", "Jo"]).code, 1);
        let json = versify(["--to", "klingon", "--json", "Ps 1:1"]);
        assert_eq!(json.code, 1);
        assert!(json
            .stdout
            .starts_with(r#"{"error":{"code":"unknown_system""#));
    }

    #[test]
    fn good_references_still_print_when_another_fails() {
        let o = versify(["--to", "hebrew", "Ps 51:1", "Bad 1:1", "Ps 51:2"]);
        assert_eq!(o.code, 1);
        assert_eq!(
            o.stdout,
            "eng Ps 51:1 -> hebrew Ps 51:3\neng Ps 51:2 -> hebrew Ps 51:4\n"
        );
        assert_eq!(o.stderr, "error: unknown book \"Bad\"\n");
    }

    #[test]
    fn usage_errors_exit_2() {
        let none: [&str; 0] = [];
        assert_eq!(versify(none).code, 2);
        assert_eq!(versify(["Ps 51:1"]).code, 2);
        assert_eq!(versify(["--list-systems", "Ps 51:1"]).code, 2);
        assert_eq!(versify(["--no-such-flag"]).code, 2);
        assert_eq!(
            versify(["Ps 51:1"]).stderr,
            "error: --to SYSTEM is required when mapping references\n\nFor more information, try '--help'.\n"
        );
    }

    #[test]
    fn help_and_version_exit_0() {
        let help = versify(["--help"]);
        assert_eq!(help.code, 0);
        assert!(help
            .stdout
            .contains("Usage: versify [OPTIONS] [REFERENCE]..."));
        assert_eq!(versify(["-V"]).stdout, "0.1.0\n");
    }
}
