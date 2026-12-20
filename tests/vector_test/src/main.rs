// Copyright 2026 The utf8parse-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle/src/main.rs say how to read it.

use utf8parse::{Parser, Receiver};

const MISTAKE: u32 = u32::MAX;
const NOTHING: u32 = u32::MAX - 1;

// All calls
struct Calls {
    all: Vec<u32>,
}

impl Receiver for Calls {
    fn codepoint(&mut self, c: char) {
        self.all.push(c as u32);
    }

    fn invalid_sequence(&mut self) {
        self.all.push(MISTAKE);
    }
}

fn number(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

// Whether these are all calls that one byte led to
fn are(calls: &Calls, call: u32) -> bool {
    if call == NOTHING { calls.all.is_empty() } else { calls.all.len() == 1 && calls.all[0] == call }
}

// Whether one byte leads to this call
fn gives(parser: &mut Parser, byte: u8, call: u32) -> bool {
    let mut calls = Calls { all: Vec::new() };
    parser.advance(&mut calls, byte);
    are(&calls, call)
}

fn is_new(parser: &Parser) -> u8 {
    (parser == &Parser::new()) as u8
}

// How many of the 256 bytes have the right answer after the input
fn next(input: &[u8], answer: &[u8]) -> usize {
    let mut right = 0;
    for byte in 0..=255u8 {
        let mut parser = Parser::new();
        let mut calls = Calls { all: Vec::new() };
        for &byte in input {
            parser.advance(&mut calls, byte);
        }
        // The same by way of a slice
        let mut other = Parser::default();
        other.advance_slice(&mut calls, input);
        let mut copy = parser.clone();
        let mut is_right = copy == other;

        let at = byte as usize * 5;
        let call = number(answer, at);
        is_right &= gives(&mut parser, byte, call) && is_new(&parser) == answer[at + 4];
        let mut calls = Calls { all: Vec::new() };
        copy.advance_slice(&mut calls, &[byte]);
        is_right &= are(&calls, call) && copy == parser;
        right += is_right as usize;
    }
    right
}

fn text(input: &[u8], answer: &[u8]) -> bool {
    // Byte by byte
    let mut parser = Parser::new();
    let mut expected: Vec<u32> = Vec::new();
    for i in 0..input.len() {
        let call = number(answer, i * 4);
        if !gives(&mut parser, input[i], call) {
            return false;
        }
        if call != NOTHING {
            expected.push(call);
        }
    }
    let last = answer[input.len() * 4];
    if is_new(&parser) != last {
        return false;
    }
    // As one slice, and then in pieces of one length
    for size in [input.len(), 1, 2, 3, 5, 16, 17, 63, 100] {
        let mut parser = Parser::new();
        let mut calls = Calls { all: Vec::new() };
        let mut rest = input;
        while rest.len() > size {
            let (piece, others) = rest.split_at(size);
            parser.advance_slice(&mut calls, piece);
            rest = others;
        }
        parser.advance_slice(&mut calls, rest);
        if calls.all != expected || is_new(&parser) != last {
            return false;
        }
    }
    true
}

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
        let input = from + 5;
        let answer = input + number(&data, from + 1) as usize;
        let (right, all, end) = if data[from] == b'n' {
            let end = answer + 256 * 5;
            (next(&data[input..answer], &data[answer..end]), 256, end)
        } else {
            let end = answer + (answer - input) * 4 + 1;
            (text(&data[input..answer], &data[answer..end]) as usize, 1, end)
        };
        passed += right;
        if right != all {
            failed += all - right;
            println!("wrong: {} of {} in the case at byte {}", all - right, all, from);
        }
        from = end;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
