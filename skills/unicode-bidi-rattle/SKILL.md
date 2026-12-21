---
name: unicode-bidi-rattle
description: Use unicode-bidi-rattle for UTF-8 text with both left-to-right and right-to-left runs, paragraph direction, embedding levels, UAX 9 ordering, or porting unicode-bidi 0.3.18 to Rattle. Includes proof guidance for preserving every character in a reordered line.
license: GPL-3.0-only
---

# Bidirectional text in Rattle

Use this library for Unicode 16.0.0 through L2. It computes character order. A renderer still handles combining
marks, mirrored glyphs and shaping. Keep logical text for storage. Applying the algorithm twice can change it.

## Set up

Use the same Rattle checkout as the calling project, pinned to `3237c1496`. For sibling checkouts, add the missing
entries to the caller’s `MODULE.bazel`.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")
bazel_dep(name = "unicode_bidi_rattle")
local_path_override(module_name = "unicode_bidi_rattle", path = "../unicode-bidi-rattle")
```

Add `"@unicode_bidi_rattle//unicode_bidi"` alongside `"@rattle//library/std"` in the target’s dependencies.
See the [example](../../example/src/main.rt) and its [proof](../../example/proofs/Lib.antt).

## Pick the right unit

- Use `BidiInfo::new(text, None)` to split paragraphs and infer their levels. Use `ParagraphBidiInfo::new`
  if all input belongs to one paragraph. A supplied level must come from 0 through 125.
- Pass a line in the original byte coordinates to `reorder_line`. Keep it within its paragraph. Both endpoints
  must be character boundaries. Keep the arrays from the constructor intact.
- Use `visual_runs` for byte ranges with a common level. The caller handles the order inside each run.
- For an index per character, call `reordered_levels_per_char` and select the line’s character interval before
  `reorder_visual`. The latter returns logical indices in visual order. Never reverse individual UTF-8 bytes.

## Reuse a contract

Read [info.rt](../../unicode_bidi/src/info.rt) and [Lib.antt](../../unicode_bidi/specs/Lib.antt).
The `ranges` clause of `BidiInfo::new` establishes valid UTF-8 ranges for paragraph entries.
The `permutes` clause of `reorder_line` supplies a list of characters, an encoding equality and a permutation.
Use `known.reorder_line.ensures.permutes` when that is the step name in the generated goal.
The example’s `shown-returns` transports the equality across `into_owned`.

## Check changes

Read [SOUNDNESS.md](../../SOUNDNESS.md) for assumptions and [README.md](../../README.md) for differences from Rust.
Run the quickstart on x86-64 Linux. A successful `bazel build //...` gives the verdict. Run the example, check
both generated files and inspect the two test summaries separately. A missing field in a proof after a code edit
is insufficient evidence of a rejected bug.
