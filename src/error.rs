use std::fmt;

/// Why a book name, reference or system name could not be read or mapped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// No book matches the name.
    UnknownBook { input: String },
    /// The abbreviation matches more than one book.
    AmbiguousBook { input: String, candidates: String },
    /// The chapter and verse part could not be read, or names a verse the system lacks.
    BadReference { input: String, reason: String },
    /// No versification system has this name.
    UnknownSystem { input: String },
    /// The system does not number this book, such as the New Testament in `hebrew`.
    NotInSystem { reference: String, system: String },
}

impl Error {
    /// A short, stable identifier for the error, used in JSON output.
    pub fn code(&self) -> &'static str {
        match self {
            Error::UnknownBook { .. } => "unknown_book",
            Error::AmbiguousBook { .. } => "ambiguous_book",
            Error::BadReference { .. } => "bad_reference",
            Error::UnknownSystem { .. } => "unknown_system",
            Error::NotInSystem { .. } => "not_in_system",
        }
    }

    /// A one-line message for people. The same text as `Display`.
    pub fn message(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownBook { input } => write!(f, "unknown book \"{input}\""),
            Error::AmbiguousBook { input, candidates } => {
                write!(f, "ambiguous book \"{input}\": could be {candidates}")
            }
            Error::BadReference { input, reason } => {
                write!(f, "bad reference \"{input}\": {reason}")
            }
            Error::UnknownSystem { input } => write!(
                f,
                "unknown system \"{input}\" (try eng, hebrew, lxx, vulgate or byz)"
            ),
            Error::NotInSystem { reference, system } => {
                write!(f, "{reference} is not numbered in the {system} system")
            }
        }
    }
}

impl std::error::Error for Error {}
