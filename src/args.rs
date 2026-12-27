//! Command-line parsing for `versify`, with std only.
//!
//! Tokens are read left to right. `--help`, `-h`, `--version` and `-V` stop parsing as soon as
//! they are read, so `versify --help --bogus` prints help and `versify --bogus --help` reports
//! `--bogus`. An option that takes a value takes the next token whatever it looks like, and `--`
//! makes every later token a reference.

/// The version `--version` prints.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const USAGE_LINE: &str = "Usage: versify [OPTIONS] [REFERENCE]...";

pub const HELP: &str = "\
Map Bible references between versification systems. References only: no verse text.

Usage: versify [OPTIONS] [REFERENCE]...

Arguments:
  [REFERENCE]...  References such as \"Ps 51:1\", \"Joel 2:28-32\" or \"Mal 4\"

Options:
      --from <SYSTEM>            System the references are numbered in (default: eng)
      --to <SYSTEM>              System to map the references to
      --list-differences <BOOK>  List the known numbering differences for BOOK (narrow with --from
                                 or --to)
      --list-systems             List the supported systems
      --json                     Print JSON instead of text
  -h, --help                     Print help
  -V, --version                  Print version

Systems: eng (English), hebrew (alias org; Masoretic), lxx (Septuagint), vulgate (Latin), byz (Byzantine Greek NT).

Examples:
  versify --from eng --to hebrew \"Ps 51:1\"
  versify --from hebrew --to eng \"Joel 3:1-5\"
  versify --list-differences Ps
  versify --from eng --to lxx --json \"Ps 23\"

Exit status: 0 on success, 1 for a reference, book or system that cannot be read or mapped, 2 for a usage error.
";

/// The parsed command line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub from: Option<String>,
    pub to: Option<String>,
    pub list_differences: Option<String>,
    pub list_systems: bool,
    pub json: bool,
    pub refs: Vec<String>,
}

/// Why parsing stopped before producing [`Args`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// `--help` or `-h`: print [`HELP`] and exit 0.
    Help,
    /// `--version` or `-V`: print [`VERSION`] and exit 0.
    Version,
    /// A usage error; the text is the whole message for stderr. Exit 2.
    Usage(String),
}

/// The long options, in the order they are declared (and offered as typo suggestions).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Opt {
    From,
    To,
    ListDifferences,
    ListSystems,
    Json,
}

impl Opt {
    const ALL: [Opt; 5] = [
        Opt::From,
        Opt::To,
        Opt::ListDifferences,
        Opt::ListSystems,
        Opt::Json,
    ];

    fn name(self) -> &'static str {
        match self {
            Opt::From => "from",
            Opt::To => "to",
            Opt::ListDifferences => "list-differences",
            Opt::ListSystems => "list-systems",
            Opt::Json => "json",
        }
    }

    /// How the option reads in errors: `--to <SYSTEM>` or `--json`.
    fn display(self) -> String {
        match self {
            Opt::From | Opt::To => format!("--{} <SYSTEM>", self.name()),
            Opt::ListDifferences => format!("--{} <BOOK>", self.name()),
            Opt::ListSystems | Opt::Json => format!("--{}", self.name()),
        }
    }
}

/// A usage error with the usage line, as the argument parser reports it.
fn usage_error(message: &str, tip: Option<String>) -> Stop {
    let tip = tip.map(|t| format!("\n\n  tip: {t}")).unwrap_or_default();
    Stop::Usage(format!(
        "error: {message}{tip}\n\n{USAGE_LINE}\n\nFor more information, try '--help'.\n"
    ))
}

fn unknown_flag(flag: &str) -> Stop {
    let bare = flag.trim_start_matches('-');
    let tip = match suggest(bare, flag != format!("--{bare}")) {
        Some(near) => format!("a similar argument exists: '--{near}'"),
        None => format!("to pass '{flag}' as a value, use '-- {flag}'"),
    };
    usage_error(&format!("unexpected argument '{flag}' found"), Some(tip))
}

/// Names longer than this are never compared for suggestions.
const MAX_SUGGEST_LEN: usize = 64;

/// The declared option closest to `query` (a flag without its dashes) within an edit budget
/// that grows with the query's length: none up to two bytes, two edits up to six, three beyond.
/// The query itself is offered only when `allow_exact` is set, which is when only its dashes
/// were wrong (`---to`). Ties keep declaration order.
fn suggest(query: &str, allow_exact: bool) -> Option<&'static str> {
    if query.is_empty() || query.len() > MAX_SUGGEST_LEN {
        return None;
    }
    let cap = match query.len() {
        0..=2 => 0,
        3..=6 => 2,
        _ => 3,
    };
    if !allow_exact && cap == 0 {
        return None;
    }
    let mut best: Option<(usize, &'static str)> = None;
    for name in Opt::ALL.map(Opt::name) {
        if name == query && !allow_exact {
            continue;
        }
        let d = edit_distance(query.as_bytes(), name.as_bytes());
        if d <= cap && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, name));
        }
    }
    best.map(|(_, name)| name)
}

/// Insert, delete, substitute and adjacent-transposition distance between two byte strings
/// (optimal string alignment).
fn edit_distance(a: &[u8], b: &[u8]) -> usize {
    let width = b.len() + 1;
    let mut d = vec![0; (a.len() + 1) * width];
    for i in 0..=a.len() {
        d[i * width] = i;
    }
    for (j, cell) in d.iter_mut().enumerate().take(width) {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[(i - 1) * width + j] + 1)
                .min(d[i * width + j - 1] + 1)
                .min(d[(i - 1) * width + j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[(i - 2) * width + j - 2] + 1);
            }
            d[i * width + j] = best;
        }
    }
    d[a.len() * width + b.len()]
}

/// Parses the arguments after the program name.
pub fn parse<I, S>(args: I) -> Result<Args, Stop>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut tokens = args.into_iter().map(Into::into);
    let mut out = Args::default();
    while let Some(token) = tokens.next() {
        if token == "--" {
            out.refs.extend(tokens.by_ref());
            break;
        }
        if let Some(body) = token.strip_prefix("--") {
            let (name, inline) = match body.split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (body, None),
            };
            match name {
                "help" | "version" => {
                    if let Some(value) = inline {
                        return Err(unexpected_value(&format!("--{name}"), &value));
                    }
                    return Err(if name == "help" {
                        Stop::Help
                    } else {
                        Stop::Version
                    });
                }
                _ => {}
            }
            let Some(opt) = Opt::ALL.into_iter().find(|o| o.name() == name) else {
                let flag = if name.is_empty() {
                    token.clone()
                } else {
                    format!("--{name}")
                };
                return Err(unknown_flag(&flag));
            };
            match opt {
                Opt::ListSystems | Opt::Json => {
                    if let Some(value) = inline {
                        return Err(unexpected_value(&opt.display(), &value));
                    }
                    if opt == Opt::Json {
                        out.json = true;
                    } else {
                        out.list_systems = true;
                    }
                }
                Opt::From | Opt::To | Opt::ListDifferences => {
                    let Some(value) = inline.or_else(|| tokens.next()) else {
                        return Err(usage_error(
                            &format!(
                                "a value is required for '{}' but none was supplied",
                                opt.display()
                            ),
                            None,
                        ));
                    };
                    let slot = match opt {
                        Opt::From => &mut out.from,
                        Opt::To => &mut out.to,
                        _ => &mut out.list_differences,
                    };
                    if slot.is_some() {
                        return Err(usage_error(
                            &format!(
                                "the argument '{}' cannot be used multiple times",
                                opt.display()
                            ),
                            None,
                        ));
                    }
                    *slot = Some(value);
                }
            }
        } else if token.len() > 1 && token.starts_with('-') {
            // A cluster of short flags: every one must be known before the first one acts.
            let shorts: Vec<char> = token[1..].chars().collect();
            if let Some(bad) = shorts.iter().find(|c| !matches!(c, 'h' | 'V')) {
                return Err(unknown_flag(&format!("-{bad}")));
            }
            return Err(if shorts[0] == 'h' {
                Stop::Help
            } else {
                Stop::Version
            });
        } else {
            out.refs.push(token);
        }
    }
    Ok(out)
}

fn unexpected_value(flag: &str, value: &str) -> Stop {
    usage_error(
        &format!("unexpected value '{value}' for '{flag}' found; no more were expected"),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage_text(args: &[&str]) -> String {
        match parse(args.iter().copied()) {
            Err(Stop::Usage(text)) => text,
            other => panic!("expected a usage error, got {other:?}"),
        }
    }

    #[test]
    fn reads_options_in_either_form() {
        let a = parse(["--from=heb", "--to", "eng", "--json", "Joel 3:1-5", "Mal 3"]).unwrap();
        assert_eq!(a.from.as_deref(), Some("heb"));
        assert_eq!(a.to.as_deref(), Some("eng"));
        assert!(a.json);
        assert_eq!(a.refs, ["Joel 3:1-5", "Mal 3"]);
    }

    #[test]
    fn a_value_option_takes_the_next_token_whatever_it_is() {
        let a = parse(["--to", "--json"]).unwrap();
        assert_eq!(a.to.as_deref(), Some("--json"));
        assert!(!a.json);
    }

    #[test]
    fn double_dash_ends_options() {
        let a = parse(["--to", "heb", "--", "--json", "-h"]).unwrap();
        assert_eq!(a.refs, ["--json", "-h"]);
        assert_eq!(parse(["-"]).unwrap().refs, ["-"]);
    }

    #[test]
    fn help_and_version_stop_at_once() {
        assert_eq!(parse(["--help", "--bogus"]), Err(Stop::Help));
        assert_eq!(parse(["-V", "--help"]), Err(Stop::Version));
        assert_eq!(parse(["-hV"]), Err(Stop::Help));
        assert_eq!(parse(["-Vh"]), Err(Stop::Version));
        assert!(matches!(parse(["--bogus", "--help"]), Err(Stop::Usage(_))));
        assert!(matches!(parse(["-hx"]), Err(Stop::Usage(_))));
    }

    #[test]
    fn usage_errors_name_the_problem() {
        assert_eq!(
            usage_text(&["--no-such-flag"]),
            "error: unexpected argument '--no-such-flag' found\n\n  tip: to pass '--no-such-flag' as a value, use '-- --no-such-flag'\n\nUsage: versify [OPTIONS] [REFERENCE]...\n\nFor more information, try '--help'.\n"
        );
        assert!(usage_text(&["--to"]).starts_with(
            "error: a value is required for '--to <SYSTEM>' but none was supplied\n\nUsage:"
        ));
        assert!(usage_text(&["--to", "a", "--to", "b"])
            .starts_with("error: the argument '--to <SYSTEM>' cannot be used multiple times\n"));
        assert!(usage_text(&["--json=1"]).starts_with(
            "error: unexpected value '1' for '--json' found; no more were expected\n"
        ));
        assert!(usage_text(&["-V=1"]).starts_with("error: unexpected argument '-=' found\n"));
        assert!(
            usage_text(&["--bogus=1"]).starts_with("error: unexpected argument '--bogus' found\n")
        );
    }

    #[test]
    fn misspelled_options_get_a_suggestion_within_budget() {
        let tip = |flag: &str| {
            usage_text(&[flag])
                .lines()
                .nth(2)
                .unwrap()
                .trim()
                .to_string()
        };
        assert_eq!(tip("--frm"), "tip: a similar argument exists: '--from'");
        assert_eq!(tip("--form"), "tip: a similar argument exists: '--from'");
        assert_eq!(tip("---to"), "tip: a similar argument exists: '--to'");
        assert_eq!(tip("--fromxxx"), "tip: a similar argument exists: '--from'");
        assert_eq!(
            tip("--list_systems"),
            "tip: a similar argument exists: '--list-systems'"
        );
        // Too short, too far, or a built-in flag: no suggestion.
        assert_eq!(tip("--t"), "tip: to pass '--t' as a value, use '-- --t'");
        assert_eq!(
            tip("--froxxx"),
            "tip: to pass '--froxxx' as a value, use '-- --froxxx'"
        );
        assert_eq!(
            tip("--helpp"),
            "tip: to pass '--helpp' as a value, use '-- --helpp'"
        );
        assert_eq!(
            tip("--lis"),
            "tip: to pass '--lis' as a value, use '-- --lis'"
        );
    }

    #[test]
    fn edit_distance_counts_adjacent_swaps_once() {
        assert_eq!(edit_distance(b"form", b"from"), 1);
        assert_eq!(edit_distance(b"froxxx", b"from"), 3);
        assert_eq!(edit_distance(b"", b"to"), 2);
    }
}
