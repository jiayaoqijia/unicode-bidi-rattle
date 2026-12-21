// Copyright 2026 The unicode-bidi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `unicode-bidi` 0.3.18.
//! ../vector_test/src/main.rs says how to read them.

#[path = "../../vector_test/src/answers.rs"]
mod answers;
mod cases;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).expect("cannot write the file"));
    let mut count = 0;
    cases::all(&mut |kind, input| {
        let output = answers::answer(kind, input);
        write!(out, "{} {} {}\n", kind as char, input.len(), output.len()).unwrap();
        out.write_all(input).unwrap();
        out.write_all(output.as_bytes()).unwrap();
        out.write_all(b"\n").unwrap();
        count += 1;
    });
    out.flush().unwrap();
    println!("{} cases", count);
}
