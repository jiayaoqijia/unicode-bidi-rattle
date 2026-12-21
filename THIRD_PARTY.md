# Third-party sources

New code and proofs are licensed under [GPL-3.0-only](LICENSE). The following sources have their own terms.

## Unicode 16.0.0

The specification follows [Unicode Standard Annex #9, revision 50](https://www.unicode.org/reports/tr9/tr9-50.html).
Unicode, Inc. publishes the [Unicode Character Database](https://www.unicode.org/Public/16.0.0/ucd/) and its tests.
The data and the tables derived from them are covered by the [Unicode License v3](licenses/unicode/LICENSE-UNICODE).

| Input | Use |
|---|---|
| [DerivedBidiClass.txt](https://www.unicode.org/Public/16.0.0/ucd/extracted/DerivedBidiClass.txt) | Character classes, including defaults for unassigned code points |
| [BidiBrackets.txt](https://www.unicode.org/Public/16.0.0/ucd/BidiBrackets.txt) | Paired brackets and their opening or closing roles |
| [BidiTest.txt](https://www.unicode.org/Public/16.0.0/ucd/BidiTest.txt) | Conformance cases by character class |
| [BidiCharacterTest.txt](https://www.unicode.org/Public/16.0.0/ucd/BidiCharacterTest.txt) | Conformance cases by code point |

[fetch_unicode.sh](tools/fetch_unicode.sh) downloads these four files and checks their SHA-256 digests.
[make_tables.py](tools/make_tables.py) uses the first two to generate the included
[specification data](unicode_bidi/specs/Data.antt) and [packed tables](unicode_bidi/src/tables.rt).
The original text files stay in the ignored `tests/vectors/ucd` directory.

## Rust crate

The UTF-8 interface follows [unicode-bidi 0.3.18](https://docs.rs/unicode-bidi/0.3.18/unicode_bidi/).
The [oracle](tests/oracle) and [Rust benchmark](bench/rust) depend on that exact release.
The published package records this [source revision](https://github.com/servo/unicode-bidi/tree/580b9c6c68fdb689916017e61d5052be3ed349b5).

Copyright 2015, The Servo Project Developers. See [AUTHORS](licenses/unicode-bidi/AUTHORS) and
[COPYRIGHT](licenses/unicode-bidi/COPYRIGHT). The crate offers a choice of the
[MIT license](licenses/unicode-bidi/LICENSE-MIT) or [Apache License 2.0](licenses/unicode-bidi/LICENSE-APACHE).

## Toolchain

[Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
are separate dependencies under Apache License 2.0. The executable includes code from Rattle’s standard library.
