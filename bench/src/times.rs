// Copyright 2026 The utf8parse-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the parser. This file also compiles against the Rust crate `utf8parse`, with which it compares: see
// README.md. There, `slice` calls `advance` with each byte.

use crate::slice;
use std::hint::black_box;
use std::time::Instant;
use utf8parse::{Parser, Receiver};

// What it is told goes into two numbers, so that nearly all of the time is the parser's.
struct Sum {
    characters: u32,
    mistakes: u32,
}

impl Receiver for Sum {
    #[inline]
    fn codepoint(&mut self, c: char) {
        self.characters = self.characters.wrapping_add(c as u32);
    }

    #[inline]
    fn invalid_sequence(&mut self) {
        self.mistakes = self.mistakes.wrapping_add(1);
    }
}

struct Random {
    state: u64,
}

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.state >> 33) % end as u64) as u32
    }
}

fn push(text: &mut Vec<u8>, c: u32) {
    let mut room = [0; 4];
    text.extend_from_slice(char::from_u32(c).unwrap().encode_utf8(&mut room).as_bytes());
}

// Words of one to eight characters with a space after each. They are `count` from `first` on.
fn words(random: &mut Random, len: usize, first: u32, count: u32) -> Vec<u8> {
    let mut text: Vec<u8> = Vec::new();
    while text.len() < len {
        for _ in 0..random.below(8) + 1 {
            push(&mut text, first + random.below(count));
        }
        text.push(b' ');
    }
    text
}

// Every character is ASCII, Cyrillic, Han or an emoji, at random, with 6, 2, 1 and 1 of 10.
fn mixed(random: &mut Random, len: usize) -> Vec<u8> {
    let mut text: Vec<u8> = Vec::new();
    while text.len() < len {
        let c = match random.below(10) {
            0 => 0x1f600 + random.below(0x50),
            1 => 0x4e00 + random.below(0x5000),
            2 | 3 => 0x430 + random.below(32),
            _ => 0x20 + random.below(95),
        };
        push(&mut text, c);
    }
    text
}

fn bytes(random: &mut Random, len: usize) -> Vec<u8> {
    let mut text: Vec<u8> = Vec::new();
    while text.len() < len {
        text.push(random.below(256) as u8);
    }
    text
}

const RUNS: usize = 30;
const ROUNDS: usize = 30;

// `best` is the time of all rounds together.
fn report(name: &str, input: &str, best: u64, len: usize) {
    let each = best * 1000 / (ROUNDS * len) as u64;
    println!("{:<14} {:<9} {:>3}.{:03} ns per byte", name, input, each / 1000, each % 1000);
}

fn one(input: &str, data: &[u8]) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut parser = Parser::new();
            let mut sum = Sum { characters: 0, mistakes: 0 };
            for &byte in black_box(data) {
                parser.advance(&mut sum, byte);
            }
            black_box(sum.characters);
            black_box(sum.mistakes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("advance", input, best, data.len());

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut parser = Parser::new();
            let mut sum = Sum { characters: 0, mistakes: 0 };
            slice(&mut parser, &mut sum, black_box(data));
            black_box(sum.characters);
            black_box(sum.mistakes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("advance_slice", input, best, data.len());
}

pub fn all() {
    let mut random = Random { state: 20261220 };
    let len = 65536;
    one("ascii", &words(&mut random, len, 'a' as u32, 26));
    one("cyrillic", &words(&mut random, len, 0x430, 32));
    one("han", &words(&mut random, len, 0x4e00, 0x5000));
    one("mixed", &mixed(&mut random, len));
    one("bytes", &bytes(&mut random, len));
}
