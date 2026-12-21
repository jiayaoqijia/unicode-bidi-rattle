# What the proofs show

The [contracts](unicode_bidi/src/info.rt) connect UTF-8 bytes to a [definition in AnTT](unicode_bidi/specs/Lib.antt).
The reference for that definition is [UAX #9, revision 50](https://www.unicode.org/reports/tr9/tr9-50.html).
The proof checker reads the definition. A human still has to compare it with the annex.

## What is proved

For callers meeting the preconditions, the library is total. The functions finish without a panic, subject to
Rattle’s resource model. The following results are specified as equalities, including the contents of the output.

| Public operation | Contract |
|---|---|
| [bidi_class](unicode_bidi/src/class.rt) | The class equals the lookup in the specification’s ranges, with L as the fallback. |
| [Level](unicode_bidi/src/level.rt) | The number stays in 0 through 126. Explicit levels stop at 125. Arithmetic checks the bound and specifies the result on failure. |
| [InitialInfo::new](unicode_bidi/src/info.rt) | Paragraph bounds and levels match P1–P3 or the supplied level. The class vector accounts for first strong isolates. |
| [BidiInfo::new](unicode_bidi/src/info.rt) | The text is preserved. The class and level vectors have one entry per byte. Levels equal the paragraph algorithm through I2. Paragraphs are valid UTF-8 ranges. |
| [ParagraphBidiInfo::new](unicode_bidi/src/info.rt) | The same calculation on a single paragraph, with no split at separators. |
| [reordered_levels](unicode_bidi/src/info.rt) | L1 changes only the requested interval in the full vector. The per-character variant selects each character’s initial byte. |
| [visual_runs](unicode_bidi/src/line.rt) | The returned boundaries equal the same-level runs of that interval in L2 order. |
| [reorder_visual](unicode_bidi/src/info.rt) | The result equals the L2 order and is a permutation of the input positions. |
| [reorder_line](unicode_bidi/src/info.rt) | The bytes equal the encoding of the reordered characters. The characters are a permutation of those in the supplied line, including duplicates. |

The permutation clause is useful without expanding the algorithm. The [example proof](example/proofs/Lib.antt)
uses it to show that converting a reordered line to an owned string preserves every character.

## Conditions on a call

- A supplied paragraph level must be at most 125. `Level::new` also admits 126 for resolved levels.
  `Level::vec` requires every input to be at most 126.
- The public fields can be edited. Preserve their length relationships. Constructors establish those relationships.
  A line must be ordered and in bounds. To return text, its endpoints must also be UTF-8 boundaries.
- Use the paragraph containing the line and the levels computed for that text. The line contract uses the supplied
  paragraph level and arrays. It cannot establish that the caller paired the right paragraph with the text.
- `Paragraph::level_at` takes a byte offset relative to its paragraph. The resulting index must be in the level vector.

## Where the argument stops

| Question | Evidence or limit |
|---|---|
| Did the definition transcribe every rule correctly? | Review it alongside the annex. The two Unicode conformance files exercise levels and order. |
| Are the Unicode data correct? | [Data.antt](unicode_bidi/specs/Data.antt) supplies the reference lists. The packed lookup is checked against those lists. Both come from one generator. The class test reads Unicode’s file separately. |
| Is this interchangeable with the Rust crate? | The [oracle](tests/oracle) compares selected inputs. The [differences](README.md#differences-from-the-rust-crate) include cases the oracle omits. |
| Are the right glyphs drawn? | The scope ends at L2. Font selection, shaping, combining-mark placement and mirroring are outside it. |
| Are inputs safe to display as source code? | Directional controls survive reordering. The contracts make no statement about a reader’s interpretation. |
| How much time or memory will it use? | Measurements cover particular texts. Allocation failure and stack exhaustion can end a program. |

A successful Rattle build checks the executable targets in [example](example), [tests](tests) and [bench](bench)
for undefined behavior together with their dependencies. This is separate from proving the result of a library
method. The Rust test drivers can abort on malformed input. The proof does not validate the test harness, the
benchmark, the table generator or binaries built with Cargo. A new application requires its own verified build.

## What the proofs rest on

The trusted parts include the specification and input data, Rattle’s front end, the AnTT checker, library contracts,
the machine model for x86-64 Linux and the build environment. See Rattle’s
[threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
A translation error can change the program that the checker sees. A stale cache can reuse an earlier proof.

## Check it yourself

Follow the [quickstart](README.md#quickstart) with Rattle at `3237c1496`. A verdict requires exit status zero
from `bazel build //...`. Check for any reported axioms. The build rules here declare none and skip no modules.
Use an empty disk cache and a fresh output base to check all proofs again.
