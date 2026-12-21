<p align="center">
  <img src="docs/logo.svg" width="112" alt="Two text runs moving in opposite directions" />
</p>

<h1 align="center">unicode-bidi-rattle</h1>

<p align="center">
  <strong>Display order for mixed left-to-right and right-to-left text</strong><br />
  The UTF-8 interface of <a href="https://docs.rs/unicode-bidi/0.3.18/unicode_bidi/">unicode-bidi 0.3.18</a>
  in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/contracts-UAX%20%239%20through%20L2-18634b" alt="Contracts through L2" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/Unicode-16.0.0-255da3" alt="Unicode 16.0.0" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="Research, unaudited" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Formal verification</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a> · <a href="#use-it-with-an-ai-model">AI skill</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

A Hebrew word inside an English sentence reads from right to left. Reversing the whole line would also reverse the
English words. The [Unicode Bidirectional Algorithm](https://www.unicode.org/reports/tr9/tr9-50.html) assigns a level
to each character and uses those levels to work out which parts of a line change places.

Here the three Hebrew letters are stored as alef, bet, gimel. In the returned string their code points appear in
the reverse order. Escapes show exactly which bytes the program is meant to encode.

```rust
use unicode_bidi::BidiInfo;

let text = "one \u{5D0}\u{5D1}\u{5D2} two\n\u{5D0}\u{5D1} 12";
let info = BidiInfo::new(text, None);
assert!(info.paragraphs.len() == 2);
let first = &info.paragraphs[0];
assert!(first.level.is_ltr());
let line = first.range.start..first.range.end;
assert!(info.reorder_line(first, line) == "one \u{5D2}\u{5D1}\u{5D0} two\n");
```

| Question | Evidence |
|---|---|
| Which characters come out, and in what order? | The contracts specify the order and separately require a permutation of the input characters. |
| Do those definitions express Unicode’s rules? | Review against revision 50 and the [Unicode conformance tests](#tests). |
| Does the API give the same results as Rust? | [Comparison cases](#tests) against 0.3.18, with [documented exceptions](#differences-from-the-rust-crate). |
| Will the text look right in a font? | Rendering lies beyond the algorithm implemented here. |

## Features

- Split UTF-8 text into paragraphs or process one paragraph at a time.
- Infer the base direction, or supply a paragraph level. Resolve directional overrides, isolates, brackets and numbers.
- Choose line breaks in the original text. Obtain display text, visual runs or an index map.
- Use an explicit permutation guarantee in a caller’s proof. The [example](example/src/main.rt) shows how.

## Quickstart

Use x86-64 Linux with AVX2, Git, GCC, Python 3, curl, sha256sum, Rust with rustup and Bazelisk as `bazel`.
Building the compiler from source can take several hours. See the
[compiler build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source).
If you already have that Rattle revision built, start with the second clone beside it.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/unicode-bidi-rattle.git
cd unicode-bidi-rattle
bazel build //...
bazel run //example
sh tools/fetch_unicode.sh
python3 -I tools/make_tables.py tests/vectors/ucd --check
bazel run //tests/conformance_test -- "$PWD/tests/vectors/ucd"
(cd tests/oracle && cargo run --release -- ../vectors/bidi.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/bidi.bin"
```

The data download and Cargo need network access. The table check leaves the tracked source untouched.
The conformance runner prints separate counts for scalar values and both directional test files.
The vector runner reads the binary file just written by the Rust oracle.

### In your own project

Use the same Rattle checkout for both modules. Add `unicode_bidi_rattle` to your `MODULE.bazel` with a
`local_path_override` pointing to this repository. Add `@unicode_bidi_rattle//unicode_bidi` to your target’s
dependencies. The [skill](skills/unicode-bidi-rattle/SKILL.md) has the configuration.

## Formal verification

The [AnTT definition](unicode_bidi/specs/Lib.antt) works on lists of code points, classes and levels.
The [implementation](unicode_bidi/src) uses arrays, stacks and indices. A contract connects the two.
For example, the public `reorder_visual` contract specifies both the exact order and a property useful to callers.

```rattle
ensures { result ≡ specs.visual_order levels.now }
ensures permutes { Perm (specs.count_from 0 (length levels.now)) result }
```

The second line lets a caller reason about duplicates and omissions without unfolding the reversal algorithm.

```mermaid
flowchart LR
    spec["UAX #9 in AnTT"] --> goals["Contract goals"]
    src["Rattle code"] --> goals
    goals --> check{"AnTT"}
    proofs["Proofs and loop invariants"] --> check
    check -->|all discharged| ok["Verified build"]
    check -->|open goal| blocked["Build fails"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class ok good
    class blocked bad
```

### What is proved

A successful `bazel build //...` checks the following claims under the stated preconditions.

| Operation | Result |
|---|---|
| `bidi_class` | Each lookup agrees with the reference ranges in [Data.antt](unicode_bidi/specs/Data.antt). |
| `BidiInfo::new` | Paragraph byte ranges, base levels, classes and per-byte levels follow the definition through I2. |
| `reordered_levels` | Rule L1 resets the specified line inside the full level vector. |
| `visual_runs` | The byte ranges are the line’s level runs in L2 order. |
| `reorder_visual` | Each input index appears once, in the specified order. |
| `reorder_line` | The result has the specified UTF-8 bytes and preserves each character with its multiplicity. |

### What the proofs rest on

The checker establishes agreement with a mathematical definition. Reading the annex and comparing the definitions
remains a separate task. The generator produces both the reference data and the packed tables. The independent
class test reads the Unicode file directly. [SOUNDNESS.md](SOUNDNESS.md) describes the preconditions, trusted
toolchain, machine model and limits of the claims. No theorem establishes that two implementations agree for
every input.

## What it took

The library contains 2,903 lines of implementation, 417 of contracts, 1,116 of specification and 7,909 of proofs
and laws. These counts include generated data, omit blank and comment-only lines and exclude the test programs.

## Design

```mermaid
flowchart TD
    input["UTF-8 in logical order"] --> p["P1–P3 · paragraphs and base levels"]
    p --> x["X1–X10 · explicit levels and isolating run sequences"]
    x --> w["W1–W7 · marks, numbers and separators"]
    w --> n["N0–N2 · brackets and neutrals"]
    n --> i["I1–I2 · resolved levels"]
    i --> l1["L1 · reset levels for a chosen line"]
    l1 --> l2["L2 · reverse spans from high levels down"]
    l2 --> text["Display text"]
    l2 --> runs["Runs or indices"]
```

An isolate lets a passage have its own direction. The outer text continues across it. The implementation scans
backwards to match isolate controls and link the level runs. Within each sequence it resolves weak types before
matching brackets. BD16 orders bracket pairs by their opening positions. If a 64th unmatched opening bracket
would enter the stack, the sequence gets an empty pair list.

Rule X9 removes some controls during resolution. The library restores entries for them and keeps the original
characters in the returned line. L2 reverses each contiguous span at or above the current level, down to the
lowest odd level. With no odd level the order stays unchanged.

## API

| Need | Entry point |
|---|---|
| Class or base direction | `bidi_class`, `get_base_direction`, `get_base_direction_full` |
| Paragraph boundaries and original classes | `InitialInfo::new` |
| Analysis of a text or one paragraph | `BidiInfo::new`, `ParagraphBidiInfo::new` |
| Levels after selecting a line | `reordered_levels`, `reordered_levels_per_char` |
| Display text or runs | `reorder_line`, `visual_runs` |
| Permutation of a supplied level list | `reorder_visual` |
| Direction and level operations | `Paragraph`, `ParagraphInfo`, `Direction`, `Level`, `LTR_LEVEL`, `RTL_LEVEL` |

Ranges are half-open byte intervals in the original text. Use a paragraph’s own range for a whole line.
For a shorter line, keep both ends on character boundaries. A supplied paragraph level must be at most 125.
Implicit resolution can reach 126. The per-character method returns levels for the entire text after resetting
the selected line. Passing a per-byte vector directly to `reorder_visual` gives byte positions and can reverse
the bytes within a character.

### What is missing

The scope ends at L2. L3 combining-mark handling, L4 mirroring, shaping and selection of line breaks belong to
the caller. The port omits the crate’s UTF-16 module, custom data sources, Serde and optional feature switches.

### Differences from the Rust crate

- [The oracle](tests/oracle/src/cases.rs) lists 3,970 scalar values excluded from the Rust class comparison.
  A separate comparison of all 1,112,064 scalars against `DerivedBidiClass.txt` found exactly those differences
  in version 0.3.18. The Unicode class test still includes them. It applies the file’s ordered defaults first.
- At BD16 stack overflow the crate stops scanning and can keep earlier pairs. This port discards the pairs as
  revision 50 specifies. The comparison skips texts containing more than 63 sampled bracket characters.
- Rust’s `visual_runs` can fail when all levels on the line are 126. The comparison then checks levels alone.
  It samples nonempty lines, and its single-paragraph cases omit paragraph separators.
- Rust can return a line unchanged if there are no odd levels before L1. If L1 introduces an odd level, the
  comparison skips the reordered string. This port also checks the paragraph direction before taking that shortcut.
- `ParagraphBidiInfo::has_rtl` here examines resolved levels. Version 0.3.18 uses the inverse of `is_pure_ltr`,
  a property of the input classes. The oracle does not compare that method on the single-paragraph type.

## Use it with an AI model

The [skill](skills/unicode-bidi-rattle/SKILL.md) covers dependencies, line ranges and the permutation proof.
The [plugin manifest](.claude-plugin/plugin.json) exposes it to Claude Code. For a manual installation, copy
`skills/unicode-bidi-rattle` to your personal skills directory.

## Layout

| Path | Contents |
|---|---|
| [unicode_bidi/src](unicode_bidi/src) | Library and contracts |
| [unicode_bidi/specs](unicode_bidi/specs) | Unicode rules, generated reference lists and laws |
| [unicode_bidi/proofs](unicode_bidi/proofs) | Loop invariants and proofs |
| [example](example) | A caller that proves character preservation |
| [tools](tools) | Hash-checked data download and reproducible table generation |
| [tests](tests) | Unicode conformance runner, Rust oracle and replay program |
| [bench](bench) | Shared benchmark source and Rust driver |

## Tests

[conformance_test](tests/conformance_test/src/main.rs) checks the class of every Unicode scalar value and
reads `BidiTest.txt` and `BidiCharacterTest.txt`. It compares the expected levels and the order of retained
indices, ignoring entries marked `x` for X9. Those tests exercise the level and permutation APIs.

[vector_test](tests/vector_test/src/main.rs) reads answers from `unicode-bidi = 0.3.18`. The inputs include short
class sequences, randomized paragraphs, deep embeddings, bracket sequences, level lists and arithmetic at the
level limits. [answers.rs](tests/vector_test/src/answers.rs) defines the compared outputs for both programs.
The [exceptions](#differences-from-the-rust-crate) are part of the comparison design.

The Linux quickstart completed both programs with zero failures.

| Input | Checks passed |
|---|---:|
| Scalar values in the class test | 1,112,064 |
| `BidiTest.txt` | 770,241 |
| `BidiCharacterTest.txt` | 91,707 |
| **Conformance total** | **1,974,012** |
| Separate Rust comparison | 165,850 |

### Planted bugs

The review ran 45 changes in separate builds of `//unicode_bidi`. A refusal counts only when a contract goal
remains open or a proof fails on a value. A broken reference to a generated field alone says little about
what a contract requires.

| Outcome | Changes | Examples |
|---|---:|---|
| Counted refusals | 34 | RLO forces left-to-right, W2 picks European digits after Arabic, L2 stops a level early |
| Excluded failures | 9 | Seven broke names, including changing the nesting limit to 124. Two left loop invariant goals without a return goal or a value mismatch. |
| Successful builds | 2 | A wrong formatting constant and a matching change to W3 in the code, contract and definition |

Eight additional builds checked individual conditions. All eight left an open return goal or failed on a value.

- Reject explicit level 125 or reject lowering a level to zero.
- Treat even levels as right-to-left or give them class R.
- Send Arabic letters to L in W3 or force a left-to-right override to R.
- Default the paragraph level to one or let the bracket stack exceed 63 openers.

The last change also broke generated names, but left the return goal for `add_bracket` open. These checks overlap
some of the earlier cases. The two sets are reported separately.

The two successful builds illustrate why independent comparisons matter. Changing `LRM` from U+200E to U+200F
does not violate a contract on the constant. Changing the W3 implementation and its definition together lets
both agree on the wrong direction for Arabic letters. Running both test programs on these two builds gave the following results.

| Change | Unicode failures | Rust comparison failures |
|---|---:|---:|
| Wrong `LRM` constant | 0 | 1 |
| W3 sends AL to L throughout | 114,741 | 44,405 |

The conformance runner constructs its own test strings. Only the Rust comparison reads the public `LRM`
constant. These two changes were tested in separate copies. The unchanged sources rebuilt successfully.

## Benchmarks

[The same source](bench/src/times.rs) times both constructors, `reorder_line` and `visual_runs`. It takes
the fastest of nine runs on Latin, Hebrew and mixed text. The short case uses one paragraph. The long case repeats
it to at least 64 KiB and calls the line methods for each paragraph. Times for line methods cover a whole pass.
The measurements below come from an Intel Xeon at 2.20 GHz on x86-64 Linux with Rattle at `3237c1496` and
Rust 1.97.1 in release mode. The constructors process the entire input. The single-paragraph constructor
treats even the repeated text as one paragraph. The line methods reuse a previously constructed `BidiInfo`.
Each short run averages 5,000 iterations and each long run averages eight.

**One paragraph, ns per call**

| Text | Method | Rattle | Rust | Rust with AVX2 |
|---|---|---:|---:|---:|
| Latin | `BidiInfo::new` | 3,957.6 | 3,512.6 | 3,622.5 |
| Latin | `ParagraphBidiInfo::new` | 3,908.0 | 3,461.3 | 3,333.8 |
| Latin | `reorder_line` | 43.3 | 61.3 | 61.0 |
| Latin | `visual_runs` | 393.6 | 573.7 | 462.1 |
| Hebrew | `BidiInfo::new` | 2,183.6 | 3,425.1 | 3,531.9 |
| Hebrew | `ParagraphBidiInfo::new` | 2,113.8 | 3,356.9 | 3,383.7 |
| Hebrew | `reorder_line` | 615.1 | 616.9 | 611.8 |
| Hebrew | `visual_runs` | 307.9 | 404.7 | 394.5 |
| Mixed | `BidiInfo::new` | 2,884.2 | 4,845.2 | 4,972.9 |
| Mixed | `ParagraphBidiInfo::new` | 2,813.8 | 4,807.8 | 4,841.0 |
| Mixed | `reorder_line` | 694.2 | 762.0 | 742.9 |
| Mixed | `visual_runs` | 454.9 | 571.9 | 556.8 |

**About 64 KiB, µs per pass**

| Text | Method | Rattle | Rust | Rust with AVX2 |
|---|---|---:|---:|---:|
| Latin | `BidiInfo::new` | 3,041.9 | 2,814.8 | 2,901.8 |
| Latin | `ParagraphBidiInfo::new` | 2,440.4 | 2,760.0 | 2,720.1 |
| Latin | `reorder_line` | 35.0 | 49.4 | 49.7 |
| Latin | `visual_runs` | 1,756.2 | 2,271.7 | 2,159.1 |
| Hebrew | `BidiInfo::new` | 2,215.0 | 3,747.6 | 3,855.5 |
| Hebrew | `ParagraphBidiInfo::new` | 1,540.5 | 3,651.9 | 3,589.3 |
| Hebrew | `reorder_line` | 2,649.4 | 3,127.2 | 2,964.3 |
| Hebrew | `visual_runs` | 2,325.7 | 2,807.0 | 2,728.6 |
| Mixed | `BidiInfo::new` | 2,740.7 | 4,799.1 | 4,731.6 |
| Mixed | `ParagraphBidiInfo::new` | 1,981.1 | 4,399.1 | 4,334.2 |
| Mixed | `reorder_line` | 2,476.3 | 2,662.4 | 2,602.8 |
| Mixed | `visual_runs` | 2,210.6 | 2,458.5 | 2,399.9 |

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

### Why keep the input and the result?

The original string records logical order. Use it for editing, searching and copying. A renderer that already
applies the bidirectional algorithm generally expects that logical input.

### Can I build this with Cargo?

Cargo builds the Rust comparison programs. The library uses Rattle contracts and requires Rattle and AnTT.

## Security

Bidirectional controls can change how text appears to a reader. This library preserves the controls and offers no
spoofing protection. See [SECURITY.md](SECURITY.md) for reporting guidance and resource limits.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks that accompany a change.

## License and credits

New work is [GPL-3.0-only](LICENSE). The interface follows the Servo Project’s Rust crate. Unicode, Inc. supplies
the data and test files. [THIRD_PARTY.md](THIRD_PARTY.md) lists the sources and their licenses.
