# Security

This is unaudited research software. Keep it out of production. Only the latest revision on `main` receives fixes.

## Reporting a problem

Use [private vulnerability reporting](https://github.com/jiayaoqijia/unicode-bidi-rattle/security/advisories/new).
Include the commit, build command, paragraph level, line byte range and a minimal input expressed as code points.
Escaping directional controls makes it possible to see the logical order of an example. Remove private text first.

Please report undefined behavior, a violated contract, a discrepancy between the specification and Unicode 16.0.0,
or a proof that relies on an undeclared assumption. Report compiler and checker problems to
[Rattle](https://github.com/anthropics/rattle).

## Limits

Display order can conceal the order in which characters were stored. Keep the original input for parsing and review.
The library preserves directional controls. It provides no spoofing detection, source-code policy or sanitization.

The [proof scope](SOUNDNESS.md) excludes time and memory limits. Long inputs can exhaust resources. A line operation
can copy the levels of the entire text. Repeating it for every short line can be expensive.
