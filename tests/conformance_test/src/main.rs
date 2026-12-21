// Copyright 2026 The unicode-bidi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Unicode's own tests: every line of BidiTest.txt and BidiCharacterTest.txt, and the class that DerivedBidiClass.txt
// gives each code point. The folder that tools/fetch_unicode.sh fills is named on the command line.

use unicode_bidi::{BidiClass, BidiInfo, Level, bidi_class};

const NAMES: [(&str, BidiClass, char); 23] = [
    ("L", BidiClass::L, 'a'),
    ("R", BidiClass::R, '\u{5d0}'),
    ("AL", BidiClass::AL, '\u{627}'),
    ("EN", BidiClass::EN, '0'),
    ("ES", BidiClass::ES, '+'),
    ("ET", BidiClass::ET, '#'),
    ("AN", BidiClass::AN, '\u{660}'),
    ("CS", BidiClass::CS, ','),
    ("NSM", BidiClass::NSM, '\u{300}'),
    ("BN", BidiClass::BN, '\u{ad}'),
    ("B", BidiClass::B, '\u{2029}'),
    ("S", BidiClass::S, '\t'),
    ("WS", BidiClass::WS, ' '),
    ("ON", BidiClass::ON, '!'),
    ("LRE", BidiClass::LRE, '\u{202a}'),
    ("LRO", BidiClass::LRO, '\u{202d}'),
    ("RLE", BidiClass::RLE, '\u{202b}'),
    ("RLO", BidiClass::RLO, '\u{202e}'),
    ("PDF", BidiClass::PDF, '\u{202c}'),
    ("LRI", BidiClass::LRI, '\u{2066}'),
    ("RLI", BidiClass::RLI, '\u{2067}'),
    ("FSI", BidiClass::FSI, '\u{2068}'),
    ("PDI", BidiClass::PDI, '\u{2069}'),
];

// The names in the lines of DerivedBidiClass.txt that start with `# @missing:`
const LONG_NAMES: [(&str, BidiClass); 5] = [
    ("Left_To_Right", BidiClass::L),
    ("Right_To_Left", BidiClass::R),
    ("Arabic_Letter", BidiClass::AL),
    ("European_Terminator", BidiClass::ET),
    ("Boundary_Neutral", BidiClass::BN),
];

struct Count {
    passed: usize,
    failed: usize,
}

impl Count {
    fn add(&mut self, what: &str, line: &str, passed: bool) {
        if passed {
            self.passed += 1;
        } else {
            self.failed += 1;
            if self.failed < 10 {
                println!("wrong: {} {}", what, line);
            }
        }
    }
}

fn read(folder: &str, name: &str) -> String {
    let path = format!("{}/{}", folder, name);
    match std::fs::read(&path) {
        Ok(data) => match String::from_utf8(data) {
            Ok(text) => return text,
            Err(_) => println!("{} is not a text", path),
        },
        Err(_) => println!("cannot read {}; run tools/fetch_unicode.sh first", path),
    }
    std::process::exit(2);
}

fn parse(text: &str, base: u32) -> usize {
    let mut value: usize = 0;
    for c in text.chars() {
        if let Some(digit) = c.to_digit(base) {
            value = value * base as usize + digit as usize;
        }
    }
    value
}

// The words between spaces and tabs
fn words(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if c == ' ' || c == '\t' {
            if start < i {
                words.push(&text[start..i]);
            }
            start = i + 1;
        }
    }
    if start < text.len() {
        words.push(&text[start..text.len()]);
    }
    words
}

fn fields(line: &str) -> Vec<&str> {
    let mut fields = Vec::new();
    let mut start = 0;
    for (i, c) in line.char_indices() {
        if c == ';' {
            fields.push(&line[start..i]);
            start = i + 1;
        }
    }
    fields.push(&line[start..line.len()]);
    fields
}

// Whether the text, given this level, has the levels and the order that the test names. A level `x` means that X9
// removes the character.
fn is_right(text: &str, level: Option<Level>, para: Option<usize>, levels: &[&str], order: &[&str]) -> bool {
    if let Some(level) = level {
        assert!(level.number() <= 125);
    }
    let info = BidiInfo::new(text, level);
    let mut found: Vec<Level> = Vec::new();
    for paragraph in &info.paragraphs {
        if let Some(para) = para {
            if paragraph.level.number() as usize != para {
                return false;
            }
        }
        let (start, end) = (paragraph.range.start, paragraph.range.end);
        assert!(start <= end && end <= info.levels.len());
        let after = info.reordered_levels(paragraph, start..end);
        for (i, _) in text.char_indices() {
            if start <= i && i < end {
                found.push(after[i]);
            }
        }
    }
    if found.len() != levels.len() {
        return false;
    }
    let mut places: Vec<usize> = Vec::new();
    let mut kept: Vec<Level> = Vec::new();
    for i in 0..levels.len() {
        if levels[i] != "x" {
            if found[i].number() as usize != parse(levels[i], 10) {
                return false;
            }
            places.push(i);
            kept.push(found[i]);
        }
    }
    let visual = BidiInfo::reorder_visual(&kept);
    if visual.len() != order.len() {
        return false;
    }
    for i in 0..visual.len() {
        if places[visual[i]] != parse(order[i], 10) {
            return false;
        }
    }
    true
}

fn bidi_test(data: &str, count: &mut Count) {
    let mut levels: Vec<&str> = Vec::new();
    let mut order: Vec<&str> = Vec::new();
    for line in data.lines() {
        if line.is_empty() || line.starts_with("#") {
            continue;
        }
        if line.starts_with("@Levels:") {
            levels = words(&line[8..line.len()]);
            continue;
        }
        if line.starts_with("@Reorder:") {
            order = words(&line[9..line.len()]);
            continue;
        }
        let parts = fields(line);
        let mut text = String::new();
        for word in words(parts[0]) {
            for (name, _, c) in NAMES {
                if name == word {
                    text.push(c);
                }
            }
        }
        let bits = parse(parts[1], 16);
        if bits & 1 != 0 {
            count.add("BidiTest, no level:", line, is_right(&text, None, None, &levels, &order));
        }
        if bits & 2 != 0 {
            count.add("BidiTest, level 0:", line, is_right(&text, Some(Level::ltr()), Some(0), &levels, &order));
        }
        if bits & 4 != 0 {
            count.add("BidiTest, level 1:", line, is_right(&text, Some(Level::rtl()), Some(1), &levels, &order));
        }
    }
}

fn bidi_character_test(data: &str, count: &mut Count) {
    for line in data.lines() {
        if line.is_empty() || line.starts_with("#") {
            continue;
        }
        let parts = fields(line);
        let mut text = String::new();
        for word in words(parts[0]) {
            if let Some(c) = char::from_u32(parse(word, 16) as u32) {
                text.push(c);
            }
        }
        let level = match parse(parts[1], 10) {
            0 => Some(Level::ltr()),
            1 => Some(Level::rtl()),
            _ => None,
        };
        let right = is_right(&text, level, Some(parse(parts[2], 10)), &words(parts[3]), &words(parts[4]));
        count.add("BidiCharacterTest:", line, right);
    }
}

// Sets the class for a range such as `0600..0605`, or for one code point.
fn set_range(classes: &mut Vec<BidiClass>, range: &str, class: BidiClass) {
    let mut first = 0;
    let mut start = 0;
    for (i, c) in range.char_indices() {
        if c == '.' {
            if start == 0 {
                first = parse(&range[0..i], 16);
            }
            start = i + 1;
        }
    }
    let last = parse(&range[start..range.len()], 16);
    if start == 0 {
        first = last;
    }
    for i in first..last + 1 {
        classes[i] = class;
    }
}

fn class_test(data: &str, count: &mut Count) {
    let mut classes = vec![BidiClass::L; 0x110000];
    for line in data.lines() {
        if line.starts_with("# @missing:") {
            let parts = fields(&line[11..line.len()]);
            for (name, class) in LONG_NAMES {
                if name == words(parts[1])[0] {
                    set_range(&mut classes, words(parts[0])[0], class);
                }
            }
        }
    }
    for line in data.lines() {
        if line.is_empty() || line.starts_with("#") {
            continue;
        }
        let parts = fields(line);
        for (name, class, _) in NAMES {
            if name == words(parts[1])[0] {
                set_range(&mut classes, words(parts[0])[0], class);
            }
        }
    }
    for i in 0..0x110000u32 {
        if let Some(c) = char::from_u32(i) {
            count.add("DerivedBidiClass:", &format!("{:x}", i), bidi_class(c) == classes[i as usize]);
        }
    }
}

fn main() {
    let folder = match std::env::args().nth(1) {
        Some(folder) => folder,
        None => {
            println!("name the folder with the files of Unicode");
            std::process::exit(2);
        }
    };
    let mut count = Count { passed: 0, failed: 0 };
    class_test(&read(&folder, "DerivedBidiClass.txt"), &mut count);
    println!("DerivedBidiClass.txt: {} code points", count.passed + count.failed);
    let before = count.passed + count.failed;
    bidi_test(&read(&folder, "BidiTest.txt"), &mut count);
    println!("BidiTest.txt: {} cases", count.passed + count.failed - before);
    let before = count.passed + count.failed;
    bidi_character_test(&read(&folder, "BidiCharacterTest.txt"), &mut count);
    println!("BidiCharacterTest.txt: {} cases", count.passed + count.failed - before);
    println!("conformance_test: {} passed, {} failed", count.passed, count.failed);
    if count.failed != 0 || count.passed < 1_000_000 {
        std::process::exit(1);
    }
}
