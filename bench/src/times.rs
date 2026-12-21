// Copyright 2026 The unicode-bidi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the main functions. This file also compiles against the Rust crate `unicode-bidi`, with which it compares: see
// README.md.

use std::hint::black_box;
use std::time::Instant;
use unicode_bidi::{BidiInfo, ParagraphBidiInfo};

// `best` is the time of all rounds together.
fn report(name: &str, text: &str, best: u64, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    println!("{:<24} {:<10} {:>9}.{} ns", name, text, tenths / 10, tenths % 10);
}

const RUNS: usize = 9;

// The same line again and again, up to this many bytes.
fn repeated(line: &str, size: usize) -> String {
    let mut text = String::new();
    while text.len() < size {
        text.push_str(line);
    }
    text
}

fn one(name: &str, line: &str, size: usize, rounds: usize) {
    let text = repeated(line, size);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(BidiInfo::new(black_box(&text), None));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("BidiInfo::new", name, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(ParagraphBidiInfo::new(black_box(&text), None));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("ParagraphBidiInfo::new", name, best, rounds);

    let info = BidiInfo::new(&text, None);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            for para in &info.paragraphs {
                let (start, end) = (para.range.start, para.range.end);
                assert!(start <= end && text.is_char_boundary(start) && text.is_char_boundary(end));
                black_box(info.reorder_line(para, start..end));
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("reorder_line", name, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            for para in &info.paragraphs {
                let (start, end) = (para.range.start, para.range.end);
                assert!(start <= end && text.is_char_boundary(start) && text.is_char_boundary(end));
                black_box(info.visual_runs(para, start..end));
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("visual_runs", name, best, rounds);
}

pub fn all() {
    // One paragraph of about 80 bytes, and then about 64 KiB with a paragraph on each line.
    let texts = [
        ("Latin", "The quick brown fox jumps over the lazy dog, and then (once more) over 12 cats.\n"),
        ("Hebrew", "\u{5E9}\u{5DC}\u{5D5}\u{5DD} \u{5E2}\u{5D5}\u{5DC}\u{5DD}, \u{5D6}\u{5D4} \u{5D8}\u{5E7}\u{5E1}\u{5D8} (\u{5E7}\u{5E6}\u{5E8}) 12 \u{5D1}\u{5E2}\u{5D1}\u{5E8}\u{5D9}\u{5EA}.\n"),
        ("Mixed", "The word \u{5E9}\u{5DC}\u{5D5}\u{5DD} (peace) and \u{2067}\u{645}\u{631}\u{62D}\u{628}\u{627} 34%\u{2069}, 5-6 \u{5D0}[b]\u{5D2}.\n"),
    ];
    for &(name, line) in &texts {
        one(name, line, 1, 5000);
    }
    println!("About 64 KiB, one paragraph for each line:");
    for &(name, line) in &texts {
        one(name, line, 65536, 8);
    }
}
