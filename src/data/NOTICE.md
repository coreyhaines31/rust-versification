# Data notice

This directory holds the only bundled data in rust-versification. It contains
numbers and references only, never verse text.

## English chapter and verse counts (`eng_counts.blood`)

- What: how many chapters each of the 66 books has and how many verses each
  chapter has, in the common English (KJV) numbering. 1,189 chapters and
  31,102 verses.
- Source: computed by `tools/gen_eng_counts.py` from the King James Version
  (1769 text) in USFM as published by eBible.org (`eng-kjv2006`). Only the
  chapter (`\c`) and verse (`\v`) markers are read; no text is kept.
- Format: this file is byte-for-byte the file shipped by
  [blood-versification](https://github.com/coreyhaines31/blood-versification)
  (`SHA256SUMS` holds its checksum), so it keeps that project's Blood syntax.
  `../data.rs` compiles it into the library and reads its three number tables.
- License: the KJV text is in the public domain (eBible.org marks it "Public
  Domain"; outside the United Kingdom no permission is needed). Chapter and
  verse counts are facts about the text. This file is distributed under the
  project's MIT license.

## Versification rules (`../rules.rs`)

- What: which chapter and verse in one system corresponds to which in another
  (for example, English Joel 2:28-32 is Hebrew Joel 3:1-5).
- Source: written by hand for the Blood version of this project from
  well-known, published numbering differences between English Bibles, the
  Hebrew Masoretic Text, the Septuagint (Rahlfs-Hanhart), the Latin Vulgate
  and the Byzantine Greek New Testament, and transcribed rule for rule into
  Rust. No third-party mapping dataset was copied.
- License: MIT, same as the rest of the project (see `../../LICENSE`).
