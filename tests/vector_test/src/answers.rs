// Copyright 2026 The unicode-bidi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What the library gives for a case, as a text. tests/oracle compiles this same file against the Rust crate
// `unicode-bidi`, and the test compiles it against this library.
//
// Each case has a letter:
//
// - `b`: `BidiInfo` and `InitialInfo` for the text, with everything that their methods say of each paragraph and of some
//   lines, and the base directions. The first byte of the input is the level to give: `-` for none, or `0` + level.
// - `p`: the same for `ParagraphBidiInfo`
// - `v`: the visual order of the levels that the bytes of the input are
// - `c`: the class of each character of the input
// - `f`: the constants
// - `l`: the methods of `Level`, for the level and the amount that the two bytes of the input are

use std::ops::Range;
use unicode_bidi::{BidiClass, BidiInfo, Direction, InitialInfo, Level, ParagraphBidiInfo, ParagraphInfo};
use unicode_bidi::{bidi_class, get_base_direction, get_base_direction_full};

pub fn number(out: &mut String, n: usize) {
    out.push_str(&format!("{} ", n));
}

// The number at `from`, and where the next one starts.
pub fn read_number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn letter(class: BidiClass) -> char {
    use BidiClass::*;
    match class {
        AL => 'a',
        AN => 'n',
        B => 'B',
        BN => 'b',
        CS => 'c',
        EN => 'e',
        ES => 's',
        ET => 't',
        FSI => '?',
        L => 'l',
        LRE => '>',
        LRI => '}',
        LRO => '/',
        NSM => 'm',
        ON => 'o',
        PDF => '=',
        PDI => ']',
        R => 'r',
        RLE => '<',
        RLI => '{',
        RLO => '|',
        S => 'S',
        WS => 'w',
    }
}

fn add_classes(out: &mut String, classes: &[BidiClass]) {
    for class in classes {
        out.push(letter(*class));
    }
    out.push(' ');
}

fn add_levels(out: &mut String, levels: &[Level]) {
    for level in levels {
        number(out, level.number() as usize);
    }
    out.push('.');
}

fn add_flag(out: &mut String, flag: bool) {
    out.push(if flag { '+' } else { '-' });
}

fn add_direction(out: &mut String, direction: Direction) {
    out.push(match direction {
        Direction::Ltr => '>',
        Direction::Rtl => '<',
        Direction::Mixed => '%',
    });
}

fn add_paragraphs(out: &mut String, paragraphs: &[ParagraphInfo]) {
    for para in paragraphs {
        assert!(para.range.start <= para.range.end);
        number(out, para.range.start);
        number(out, para.range.end);
        number(out, para.level.number() as usize);
        number(out, para.len());
    }
    out.push('.');
}

fn add_runs(out: &mut String, runs: &[Range<usize>]) {
    for run in runs {
        number(out, run.start);
        number(out, run.end);
    }
    out.push('.');
}

// Rust's `visual_runs` panics for a line with no level below 126.
fn is_highest(levels: &[Level], line: (usize, usize)) -> bool {
    for i in line.0..line.1 {
        if levels[i].number() < 126 {
            return false;
        }
    }
    true
}

// The start of the character that has the byte at `at`.
fn boundary(text: &str, at: usize) -> usize {
    let mut i = at;
    while !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}

// A few lines of a paragraph, none of them empty
fn lines(text: &str, start: usize, end: usize) -> Vec<(usize, usize)> {
    let mut lines = vec![(start, end)];
    let len = end - start;
    let a = boundary(text, start + len / 3);
    let b = boundary(text, start + len / 2);
    if start < a {
        lines.push((start, a));
    }
    if a < b {
        lines.push((a, b));
    }
    if start < b && b < end {
        lines.push((b, end));
    }
    lines
}

fn add_line(
    out: &mut String,
    levels: &[Level],
    per_char: &[Level],
    from_runs: &[Level],
    runs: &[Range<usize>],
    reordered: &str,
    before: &[Level],
    line: (usize, usize),
) {
    add_levels(out, levels);
    add_levels(out, per_char);
    add_flag(out, levels == from_runs);
    add_runs(out, runs);
    // Rust's `reorder_line` gives the line as it is if there was no odd level before L1, though L1 may have made some.
    if is_fine(before, levels, line) {
        out.push_str(reordered);
    }
    out.push('.');
}

fn is_fine(before: &[Level], after: &[Level], line: (usize, usize)) -> bool {
    let mut odd_before = false;
    let mut odd_after = false;
    for i in line.0..line.1 {
        odd_before = odd_before || before[i].is_rtl();
        odd_after = odd_after || after[i].is_rtl();
    }
    odd_before || !odd_after
}

fn given(byte: u8) -> Option<Level> {
    if byte == b'-' {
        return None;
    }
    match Level::new_explicit(byte - b'0') {
        Ok(level) => Some(level),
        Err(_) => None,
    }
}

fn text_answer(input: &[u8]) -> String {
    let mut out = String::new();
    let text = match std::str::from_utf8(&input[1..]) {
        Ok(text) => text,
        Err(_) => return out,
    };
    let level = given(input[0]);
    if let Some(level) = level {
        assert!(level.number() <= 125);
    }
    let first = InitialInfo::new(text, level);
    add_classes(&mut out, &first.original_classes);
    add_paragraphs(&mut out, &first.paragraphs);
    let info = BidiInfo::new(text, level);
    add_flag(&mut out, first.original_classes == info.original_classes && first.paragraphs == info.paragraphs);
    add_levels(&mut out, &info.levels);
    add_flag(&mut out, info.has_rtl());
    for para in &info.paragraphs {
        let (start, end) = (para.range.start, para.range.end);
        assert!(start < end && end <= info.levels.len());
        let known = unicode_bidi::Paragraph::new(&info, para);
        add_direction(&mut out, known.direction());
        number(&mut out, known.level_at((end - start) / 2).number() as usize);
        for (start, end) in lines(text, start, end) {
            assert!(start <= end && text.is_char_boundary(start) && text.is_char_boundary(end));
            let levels = info.reordered_levels(para, start..end);
            let per_char = info.reordered_levels_per_char(para, start..end);
            if is_highest(&levels, (start, end)) {
                add_levels(&mut out, &levels);
                continue;
            }
            let (from_runs, runs) = info.visual_runs(para, start..end);
            let reordered = info.reorder_line(para, start..end);
            add_line(&mut out, &levels, &per_char, &from_runs, &runs, &reordered, &info.levels, (start, end));
        }
    }
    add_direction(&mut out, get_base_direction(text));
    add_direction(&mut out, get_base_direction_full(text));
    out
}

fn paragraph_answer(input: &[u8]) -> String {
    let mut out = String::new();
    let text = match std::str::from_utf8(&input[1..]) {
        Ok(text) => text,
        Err(_) => return out,
    };
    let level = given(input[0]);
    if let Some(level) = level {
        assert!(level.number() <= 125);
    }
    let info = ParagraphBidiInfo::new(text, level);
    add_classes(&mut out, &info.original_classes);
    add_levels(&mut out, &info.levels);
    number(&mut out, info.paragraph_level.number() as usize);
    add_flag(&mut out, info.is_pure_ltr);
    if text.len() > 0 {
        add_direction(&mut out, info.direction());
        for (start, end) in lines(text, 0, text.len()) {
            assert!(start <= end && text.is_char_boundary(start) && text.is_char_boundary(end));
            let levels = info.reordered_levels(start..end);
            let per_char = info.reordered_levels_per_char(start..end);
            if is_highest(&levels, (start, end)) {
                add_levels(&mut out, &levels);
                continue;
            }
            let (from_runs, runs) = info.visual_runs(start..end);
            let reordered = info.reorder_line(start..end);
            add_line(&mut out, &levels, &per_char, &from_runs, &runs, &reordered, &info.levels, (start, end));
        }
    }
    out
}

fn order_answer(input: &[u8]) -> String {
    let mut out = String::new();
    let mut levels = Vec::new();
    for &byte in input {
        if let Ok(level) = Level::new(byte) {
            levels.push(level);
        }
    }
    for place in BidiInfo::reorder_visual(&levels) {
        number(&mut out, place);
    }
    out
}

fn class_answer(input: &[u8]) -> String {
    let mut out = String::new();
    if let Ok(text) = std::str::from_utf8(input) {
        for c in text.chars() {
            out.push(letter(bidi_class(c)));
        }
    }
    out
}

fn add_result(out: &mut String, level: Option<Level>) {
    match level {
        Some(level) => number(out, level.number() as usize),
        None => out.push('!'),
    }
}

fn level_answer(input: &[u8]) -> String {
    let mut out = String::new();
    let amount = input[1];
    add_result(&mut out, Level::new_explicit(input[0]).ok());
    let level = Level::new(input[0]).ok();
    add_result(&mut out, level);
    if let Some(level) = level {
        add_flag(&mut out, level.is_ltr());
        add_flag(&mut out, level.is_rtl());
        out.push(letter(level.bidi_class()));
        add_result(&mut out, level.new_explicit_next_ltr().ok());
        add_result(&mut out, level.new_explicit_next_rtl().ok());
        add_result(&mut out, level.new_lowest_ge_rtl().ok());
        let mut changed = level;
        let done = changed.raise(amount).is_ok();
        add_flag(&mut out, done);
        add_result(&mut out, Some(changed));
        let mut changed = level;
        let done = changed.raise_explicit(amount).is_ok();
        add_flag(&mut out, done);
        add_result(&mut out, Some(changed));
        let mut changed = level;
        let done = changed.lower(amount).is_ok();
        add_flag(&mut out, done);
        add_result(&mut out, Some(changed));
    }
    out
}

fn constants() -> String {
    use unicode_bidi::format_chars::*;
    let mut out = String::new();
    for c in [ALM, LRM, RLM, LRI, RLI, FSI, PDI, LRE, RLE, PDF, LRO, RLO] {
        out.push(c);
    }
    let version = unicode_bidi::UNICODE_VERSION;
    for part in [version.0, version.1, version.2] {
        number(&mut out, part as usize);
    }
    out
}

pub fn answer(kind: u8, input: &[u8]) -> String {
    match kind {
        b'b' => text_answer(input),
        b'p' => paragraph_answer(input),
        b'v' => order_answer(input),
        b'c' => class_answer(input),
        b'f' => constants(),
        _ => level_answer(input),
    }
}
