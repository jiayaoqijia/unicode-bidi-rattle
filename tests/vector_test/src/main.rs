// Copyright 2026 The unicode-bidi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. A case is a line
// `KIND INPUT OUTPUT`, where the last two are numbers of bytes. Those of the input follow the line, then those of the
// output, and then a line break. answers.rs says what the kinds are.

mod answers;

use answers::{answer, read_number};

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (input, next) = read_number(&data, from + 2);
        let (output, start) = read_number(&data, next);
        let middle = start + input;
        let end = middle + output;
        if answer(kind, &data[start..middle]).as_bytes() == &data[middle..end] {
            passed += 1;
        } else {
            failed += 1;
            if failed < 10 {
                println!("wrong: the case at byte {}", from);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
