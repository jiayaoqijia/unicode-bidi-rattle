# Contributing

Please discuss large changes in an issue first. Follow [SECURITY.md](SECURITY.md) for confidential reports.

## Verification

Use the [quickstart](README.md#quickstart) on x86-64 Linux. Record the compiler revision, commands and results.

1. Read the affected rule in [UAX #9](https://www.unicode.org/reports/tr9/tr9-50.html) and its definition in
   [Lib.antt](unicode_bidi/specs/Lib.antt). Keep caller guarantees and preconditions intact.
2. Add a regression case. For an intentional difference from the Rust crate, give a minimal input and the expected
   Unicode result. Explain any change to the oracle’s coverage.
3. Use `bazel run //unicode_bidi:unicode_bidi.dev` to inspect open goals. Only a successful `bazel build //...`
   gives a verdict. Keep all proofs enabled and free of axioms.
4. Run the example, check the generated tables and run both test programs. Report failures and skipped work.
5. Make a plausible wrong change in an isolated copy. Check that a contract goal stays open or a proof fails on a
   value. A renamed proof step alone says nothing about the contract.

## Code and data

Use safe Rattle without external runtime dependencies. Keep the UTF-8 API close to the crate. Generate
`unicode_bidi/src/tables.rt` and `unicode_bidi/specs/Data.antt` together with [make_tables.py](tools/make_tables.py).
For a Unicode update, review the annex, file digests, version constants, conformance data and licenses together.

Keep one change per pull request. Include the rule number and evidence for the change. We run builds on Linux
machines and have no hosted CI. The [project skill](skills/unicode-bidi-rattle/SKILL.md) explains the main contracts.

## License

Contributions are under [GPL-3.0-only](LICENSE). Follow the copyright and SPDX headers in neighboring files.
Record third-party material and its license in [THIRD_PARTY.md](THIRD_PARTY.md).
