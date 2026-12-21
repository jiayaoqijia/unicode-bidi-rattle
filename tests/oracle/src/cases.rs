// Copyright 2026 The unicode-bidi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! The inputs of the cases. They leave out what the library and the crate are known to do differently. The README lists
//! that.

use unicode_bidi::{BidiClass, bidi_class};

/// Code points that no character has, whose class in the crate isn't the one that Unicode's data file gives
const OTHER_CLASS: &[(u32, u32)] = &[
    (0x86b, 0x86f), (0x88f, 0x88f), (0x892, 0x896), (0x2065, 0x2065), (0xfdd0, 0xfdef), (0xfff0, 0xfff8),
    (0xfffe, 0xffff), (0x10d28, 0x10d2f), (0x10d3a, 0x10d3f), (0x10ec0, 0x10ec1), (0x10ec5, 0x10efb),
    (0x10f5a, 0x10f6f), (0x1ec70, 0x1ec70), (0x1ecb5, 0x1ecbf), (0x1ed00, 0x1ed00), (0x1ed3e, 0x1ed4f),
    (0x1fffe, 0x1ffff), (0x2fffe, 0x2ffff), (0x3fffe, 0x3ffff), (0x4fffe, 0x4ffff), (0x5fffe, 0x5ffff),
    (0x6fffe, 0x6ffff), (0x7fffe, 0x7ffff), (0x8fffe, 0x8ffff), (0x9fffe, 0x9ffff), (0xafffe, 0xaffff),
    (0xbfffe, 0xbffff), (0xcfffe, 0xcffff), (0xdfffe, 0xe0000), (0xe0002, 0xe001f), (0xe0080, 0xe00ff),
    (0xe01f0, 0xe0fff), (0xefffe, 0xeffff), (0xffffe, 0xfffff), (0x10fffe, 0x10ffff),
];

/// Characters of each class, from one byte to four
const SAMPLES: &[&str] = &[
    "ab\u{e9}\u{3b1}\u{4e00}\u{10400}\u{200e}",
    "\u{5d0}\u{5d1}\u{7c0}\u{10800}\u{200f}",
    "\u{627}\u{628}\u{710}\u{1ee00}\u{61c}",
    "019\u{b2}\u{6f1}\u{1d7ce}",
    "\u{660}\u{661}\u{6dd}\u{10e60}",
    "+-\u{207a}\u{fb29}",
    ",.:/\u{a0}\u{202f}",
    "#$%\u{b0}\u{20ac}\u{a830}",
    "\u{300}\u{5b0}\u{64b}\u{20d0}\u{e0100}",
    "!&*;\u{2028}\u{2190}\u{1f600}",
    " \u{2003}\u{3000}",
    "\t\u{b}\u{1f}",
    "\0\u{ad}\u{200b}\u{feff}\u{1d173}",
    "()[]{}<>\u{2329}\u{232a}\u{3008}\u{3009}\u{ff08}\u{ff09}\u{298b}\u{298e}",
    "\u{202a}\u{202b}\u{202d}\u{202e}",
    "\u{202c}",
    "\u{2066}\u{2067}\u{2068}",
    "\u{2069}",
    "\n\r\u{85}\u{2029}\u{1c}",
];

pub struct Random {
    state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn sample(&mut self, class: usize) -> char {
        let count = SAMPLES[class].chars().count();
        SAMPLES[class].chars().nth(self.below(count)).unwrap()
    }

    /// A character that the library and the crate give one class
    fn any(&mut self) -> char {
        loop {
            let end = if self.below(2) == 0 { 0x3000 } else { 0x20000 };
            if let Some(c) = char::from_u32(self.below(end) as u32) {
                if has_one_class(c) {
                    return c;
                }
            }
        }
    }

    /// Text by one of several mixes
    fn text(&mut self, len: usize, separators: bool) -> String {
        let mix = self.below(8);
        let few: Vec<usize> = (0..3).map(|_| self.below(SAMPLES.len())).collect();
        let last = if separators { SAMPLES.len() } else { SAMPLES.len() - 1 };
        let mut text = String::new();
        for _ in 0..len {
            let class = match mix {
                0 | 1 => self.below(last),
                // Explicit formatting, and little else
                2 => [0, 1, 3, 14, 14, 15, 16, 16, 17][self.below(9)],
                // Numbers and what stands between them
                3 => [0, 1, 2, 3, 3, 4, 5, 6, 7, 7, 8, 12][self.below(12)],
                // Brackets
                4 => [0, 1, 4, 8, 9, 13, 13, 13][self.below(8)],
                // Isolates
                5 => [0, 1, 2, 8, 10, 16, 16, 17, 17][self.below(9)],
                6 => few[self.below(few.len())].min(last - 1),
                _ => {
                    let c = self.any();
                    if separators || bidi_class(c) != BidiClass::B {
                        text.push(c);
                    }
                    continue;
                }
            };
            text.push(self.sample(class));
        }
        text
    }

    fn level(&mut self) -> u8 {
        [b'-', b'-', b'-', b'0', b'1', b'2', b'0' + 124, b'0' + 125][self.below(8)]
    }
}

fn has_one_class(c: char) -> bool {
    !OTHER_CLASS.iter().any(|&(first, last)| first <= c as u32 && c as u32 <= last)
}

/// More than 63 brackets may be open at a time in the text. BD16 then finds no pairs, but the crate keeps some.
fn has_many_brackets(text: &str) -> bool {
    text.chars().filter(|c| SAMPLES[13].contains(*c)).count() > 63
}

pub fn all(case: &mut dyn FnMut(u8, &[u8])) {
    let mut random = Random { state: 9 };
    let give = |level: u8, text: &str, case: &mut dyn FnMut(u8, &[u8])| {
        if has_many_brackets(text) {
            return;
        }
        let mut input = vec![level];
        input.extend_from_slice(text.as_bytes());
        case(b'b', &input);
        if !text.chars().any(|c| bidi_class(c) == BidiClass::B) {
            case(b'p', &input);
        }
    };

    // Every text of up to three classes
    let classes: Vec<char> = SAMPLES.iter().map(|sample| sample.chars().next().unwrap()).collect();
    for level in [b'-', b'0', b'1'] {
        give(level, "", case);
        for &a in &classes {
            give(level, &a.to_string(), case);
            for &b in &classes {
                give(level, &[a, b].iter().collect::<String>(), case);
                for &c in &classes {
                    give(level, &[a, b, c].iter().collect::<String>(), case);
                }
            }
        }
    }

    for round in 0..60_000 {
        let len = random.below(if round % 10 == 0 { 200 } else { 24 });
        let separators = random.below(3) == 0;
        let level = random.level();
        let text = random.text(len, separators);
        give(level, &text, case);
    }

    // Nesting past the highest level
    for round in 0..400 {
        let mut text = String::new();
        let depth = 50 + random.below(100);
        for i in 0..depth {
            let class = if round % 2 == 0 { [14, 16][i % 2] } else { [14, 16][random.below(2)] };
            text.push(random.sample(class));
            if random.below(4) == 0 {
                text.push_str(&random.text(2, false));
            }
        }
        text.push_str(&random.text(5, false));
        for _ in 0..random.below(150) {
            let class = [15, 17][random.below(2)];
            text.push(random.sample(class));
            if random.below(4) == 0 {
                text.push_str(&random.text(2, false));
            }
        }
        let level = random.level();
        give(level, &text, case);
    }

    // As many open brackets as BD16 allows
    for open in 55..=63 {
        let inner = "a\u{5d0}";
        let text = format!("{}{}{}", "(".repeat(open), inner, ")".repeat(63 - open));
        give(b'-', &text, case);
        give(b'1', &text, case);
    }

    for round in 0..4_000 {
        let most = if round % 2 == 0 { 6 } else { 127 };
        let levels: Vec<u8> = (0..random.below(40)).map(|_| random.below(most) as u8).collect();
        case(b'v', &levels);
    }

    // The class of every character but those above
    for first in (0..0x110000u32).step_by(0x400) {
        let text: String = (first..first + 0x400).filter_map(char::from_u32).filter(|&c| has_one_class(c)).collect();
        case(b'c', text.as_bytes());
    }

    case(b'f', b"");

    for level in 0..=255u8 {
        for amount in [0, 1, 2, 3, level, 125 - level.min(125), 126 - level.min(126), 127, 130, 255] {
            case(b'l', &[level, amount]);
        }
    }
}
