//! Maps Bible references between versification systems: English, Hebrew (Masoretic), Greek
//! (Septuagint and Byzantine) and Latin (Vulgate).
//!
//! English Psalm 51:1 is Hebrew Psalm 51:3 and Greek and Latin Psalm 50:3; English Joel 2:28-32
//! is Hebrew Joel 3:1-5. This library tells you which.
//!
//! It works with references only. It contains no Bible text and makes no network calls:
//! everything runs locally from rules compiled into the library.
//!
//! ```
//! use versification::{map_reference, System};
//!
//! let m = map_reference("Ps 51:1", System::Eng, System::Hebrew).unwrap();
//! assert_eq!(m.target, "Ps 51:3");
//!
//! let m = map_reference("Mal 4", System::Eng, System::Hebrew).unwrap();
//! assert_eq!(m.target, "Mal 3:19-24");
//! ```
//!
//! For many lookups, build a [`Table`] once and reuse it.

mod books;
mod data;
mod differences;
mod error;
mod mapping;
mod reference;
mod rules;
mod systems;
mod table;

pub use books::{normalize_book_name, parse_book, Book};
pub use differences::{Difference, DifferenceKind};
pub use error::Error;
pub use mapping::{map_reference, Mapping, Segment, SegmentKind};
pub use reference::{format_range, format_verses, parse_reference, Loc, Reference};
pub use rules::{all_rules, Kind, Rule, Span};
pub use systems::System;
pub use table::{Hit, Table};
