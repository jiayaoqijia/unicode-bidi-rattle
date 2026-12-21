#!/bin/sh
# Copyright 2026 The unicode-bidi-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
#
# Fetches the files of Unicode 16.0.0 that the tables are made from and that the tests read, into tests/vectors/ucd.
# They come under Unicode's license, a copy of which is in licenses/unicode. Each is checked against its hash.
set -eu
cd "$(dirname "$0")/.."
mkdir -p tests/vectors/ucd
cd tests/vectors/ucd
while read -r hash path; do
    file=$(basename "$path")
    if ! echo "$hash  $file" | sha256sum -c --status 2>/dev/null; then
        curl -fsSL -o "$file" "https://www.unicode.org/Public/16.0.0/ucd/$path"
        echo "$hash  $file" | sha256sum -c --quiet
    fi
done <<'LIST'
93e5eb9d88ca89dcf895f5576486a3363762ad2aa8f2db2fa56fe60cb82b9520 BidiTest.txt
d04a51a90052dcd71c4e91ee5b3a9d973ee35c12406b5a99875ac8163c8f2804 BidiCharacterTest.txt
b8f32554c6f658821fb0ee742d21c5b1f2086b9bf13071fed04894b022f93d67 BidiBrackets.txt
71ed943a49c58568d8d92e80ecc2ba2f06e62aee9c8ebb0e6e8bd2c3ed8b180e extracted/DerivedBidiClass.txt
LIST
ls -l
