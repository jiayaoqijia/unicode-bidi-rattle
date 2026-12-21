#!/usr/bin/env python3
# Copyright 2026 The unicode-bidi-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
"""Makes the lists of the definition and the packed tables of the code from the files of the Unicode Character Database.

    tools/fetch_unicode.sh
    python3 -I tools/make_tables.py tests/vectors/ucd [--check]

It writes unicode_bidi/specs/Data.antt and unicode_bidi/src/tables.rt, or with --check says whether they are what it
would write. The proof checker compares the tables with the lists, so of these two only the lists have to be trusted.
"""

import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "unicode_bidi")
BLOCK = 128
END = 0x110000
SHORT = {
    "Left_To_Right": "L", "Right_To_Left": "R", "Arabic_Letter": "AL", "European_Terminator": "ET",
    "Boundary_Neutral": "BN",
}
# U+232A is canonically equivalent to U+3009, and U+2329 to U+3008. BD16 names this one pair, and says that there will
# be no others.
SAME = {0x2329: 0x3008}


def read_classes(path):
    """DerivedBidiClass.txt: the lines `@missing` first, each of which overrides those before it, and then the rows."""
    missing, rows = [], []
    for line in open(path, encoding="utf-8"):
        found = re.match(r"# @missing: (\w+)\.\.(\w+); (\w+)", line)
        if found:
            missing.append((int(found[1], 16), int(found[2], 16), SHORT[found[3]]))
        line = line.split("#")[0].strip()
        if line:
            places, name = (part.strip() for part in line.split(";"))
            ends = places.split("..")
            rows.append((int(ends[0], 16), int(ends[-1], 16), name))
    classes = [None] * END
    for first, last, name in missing + rows:
        for c in range(first, last + 1):
            classes[c] = name
    assert None not in classes
    return classes


def read_brackets(path):
    """BidiBrackets.txt: each opening bracket with its closing one."""
    pairs = []
    for line in open(path, encoding="utf-8"):
        line = line.split("#")[0].strip()
        if line:
            c, other, kind = (part.strip() for part in line.split(";"))
            if kind == "o":
                pairs.append((int(c, 16), int(other, 16)))
    return sorted(pairs)


def ranges_of(values, otherwise):
    ranges = []
    for c, value in enumerate(values):
        if ranges and ranges[-1][2] == value:
            ranges[-1][1] = c
        else:
            ranges.append([c, c, value])
    return [r for r in ranges if r[2] != otherwise]


def pack(values, size):
    """Splits the values into blocks, and gives each block's number and the blocks."""
    blocks, index = {}, []
    blocks[tuple([values[-3]] * size)] = 0
    for start in range(0, len(values), size):
        index.append(blocks.setdefault(tuple(values[start : start + size]), len(blocks)))
    return index, list(blocks)


def lines_of(words, indent=4, width=118):
    out, line = [], " " * indent
    for i, word in enumerate(words):
        word += "," if i + 1 < len(words) else ""
        if len(line) + 1 + len(word) > width and line.strip():
            out.append(line)
            line = " " * indent
        line += (" " if line.strip() else "") + word
    return "\n".join(out + [line])


HEAD = """{0} Copyright 2026 The unicode-bidi-rattle Authors
{0} SPDX-License-Identifier: GPL-3.0-only AND Unicode-3.0
"""


def specs(classes, brackets):
    ranges = ranges_of(classes, "L")
    names = sorted({r[2] for r in ranges})
    rows = lines_of(["(0x%04X, 0x%04X, %s)" % tuple(r) for r in ranges])
    pairs = lines_of(["(0x%04X, 0x%04X, 0x%04X)" % (a, b, SAME.get(a, a)) for a, b in brackets])
    return HEAD.format("--") + """
-- The data of Unicode 16.0.0 that the definition needs, written by `tools/make_tables.py` from the files
-- DerivedBidiClass.txt and BidiBrackets.txt of the Unicode Character Database. Each list is in order.

from Prim.Native.Nat use ℕ
from Rattle.unicode_bidi.types use
    %s, class-BidiClass as BidiClass
from std.List use List, [], ◌∷◌

-- Bidi_Class. All characters from the first to the second have this class, and those in no range have L.
unfoldable pub classes : List (ℕ × ℕ × BidiClass)
classes = [
%s
  ]

-- Bidi_Paired_Bracket: an opening bracket, its closing bracket, and what stands for the pair. That is the opening
-- bracket, but U+2329 and U+232A are canonically equivalent to U+3008 and U+3009, so the four are one pair (BD16).
unfoldable pub brackets : List (ℕ × ℕ × ℕ)
brackets = [
%s
  ]
""" % (", ".join(names), rows, pairs)


def tables(classes, brackets):
    index, rows = pack(classes, BLOCK)
    marks = [0] * END
    for a, b in brackets:
        marks[a] = 2 * SAME.get(a, a) + 1
        marks[b] = 2 * SAME.get(a, a)
        assert classes[a] == classes[b] == "ON"
    mark_index, mark_rows = pack(marks[:0x10000], BLOCK)
    assert not any(marks[0x10000:]) and max(index) < 256 and max(mark_index) < 256
    names = sorted(set(classes))
    rows = [[sum(names.index(row[i + j]) << (8 * j) for j in range(8)) for i in range(0, BLOCK, 8)] for row in rows]
    text = HEAD.format("//") + """
//! The tables for Unicode 16.0.0, written by `tools/make_tables.py`. The proof checker compares them with
//! `specs/Data.antt`.

use crate::class::BidiClass::{self, %s};

/// The version of Unicode whose data this is.
pub const UNICODE_VERSION: (u64, u64, u64) = (16, 0, 0);
""" % ", ".join(names)
    for doc, name, kind, words in [
        ("The class of each character: the block of each 128 characters.", "CLASS_INDEX", "u8", index),
        ("The blocks of 128 classes, each as its place in `CLASSES`. A number has eight of them, the first in its lowest\n"
         "/// byte.", "CLASS_ROWS", "[u64; %d]" % (BLOCK // 8), rows),
        ("The classes by name.", "CLASSES", "BidiClass", names),
        ("The brackets below U+10000: the block of each 128 characters.", "BRACKET_INDEX", "u8", mark_index),
        ("The blocks. An entry is 0 if the character is no bracket. Otherwise it is twice what stands for the pair, and 1\n"
         "/// more if the bracket opens.", "BRACKET_ROWS", "[u32; %d]" % BLOCK, mark_rows),
    ]:
        if kind.startswith("["):
            body = "\n".join("    [\n%s,\n    ]," % lines_of([hex(word) if word > 0xFFFFFF else str(word) for word in row], 8) for row in words)
        else:
            body = lines_of([str(word) for word in words]) + ","
        text += "\n/// %s\npub(crate) static %s: [%s; %d] = [\n%s\n];\n" % (doc, name, kind, len(words), body)
    return text


def main():
    folder = sys.argv[1]
    classes = read_classes(os.path.join(folder, "DerivedBidiClass.txt"))
    brackets = read_brackets(os.path.join(folder, "BidiBrackets.txt"))
    for path, text in [("specs/Data.antt", specs(classes, brackets)), ("src/tables.rt", tables(classes, brackets))]:
        path = os.path.join(ROOT, path)
        if "--check" in sys.argv:
            if open(path, encoding="utf-8").read() != text:
                sys.exit("%s differs from what the data files give" % path)
        else:
            with open(path, "w", encoding="utf-8") as out:
                out.write(text)
    print("the tables are those of the data files" if "--check" in sys.argv else "written")


main()
