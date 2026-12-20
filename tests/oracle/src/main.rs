// Copyright 2026 The utf8parse-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `utf8parse` 0.2.2.
//!
//! A case is a letter, the length of its input in four bytes, the input, and the answer. All numbers have their lowest
//! byte first. A call is four bytes: the character, or `MISTAKE`, or `NOTHING` if a byte led to no call.
//!
//! - `n`: what comes next. For each byte from 0 to 255, a new parser gets the input and then that byte. The answer has
//!   the call for the byte, and then a 1 if the parser is equal to a new one afterwards, and else a 0.
//! - `t`: a text. One parser gets all of it. The answer has the call for each byte, and then that 1 or 0.

use std::io::Write;
use utf8parse::{Parser, Receiver};

const MISTAKE: u32 = u32::MAX;
const NOTHING: u32 = u32::MAX - 1;

/// The call of the last byte
struct Last {
    call: u32,
}

impl Receiver for Last {
    fn codepoint(&mut self, c: char) {
        assert_eq!(self.call, NOTHING);
        self.call = c as u32;
    }

    fn invalid_sequence(&mut self) {
        assert_eq!(self.call, NOTHING);
        self.call = MISTAKE;
    }
}

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn character(&mut self) -> char {
        let (from, count) = match self.below(8) {
            0..=2 => (0, 0x80),
            3 => (0x80, 0x780),
            4 => (0x800, 0xd000),
            5 => (0xe000, 0x2000),
            6 => (0x1_0000, 0x10_0000),
            _ => (0x7f0, 0x20),
        };
        char::from_u32((from + self.below(count)) as u32).unwrap()
    }

    /// A text with long runs of ASCII between other characters
    fn text(&mut self, len: usize) -> Vec<u8> {
        let mut text = String::new();
        while text.len() < len {
            if self.below(3) == 0 {
                for _ in 0..self.below(40) {
                    text.push((32 + self.below(95)) as u8 as char);
                }
            }
            for _ in 0..self.below(12) {
                text.push(self.character());
            }
        }
        text.into_bytes()
    }

    /// Bytes that are often at the edge of a range of table 3-7
    fn edges(&mut self, len: usize) -> Vec<u8> {
        const EDGES: [u8; 26] = [
            0x00, 0x7f, 0x80, 0x8f, 0x90, 0x9f, 0xa0, 0xbf, 0xc0, 0xc1, 0xc2, 0xdf, 0xe0, 0xe1, 0xec, 0xed, 0xee, 0xef,
            0xf0, 0xf1, 0xf3, 0xf4, 0xf5, 0xff, 0x41, 0x1b,
        ];
        (0..len).map(|_| EDGES[self.below(26)]).collect()
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
}

impl Cases {
    fn put(&mut self, bytes: &[u8]) {
        self.out.write_all(bytes).unwrap();
    }

    fn start(&mut self, kind: u8, input: &[u8]) {
        self.put(&[kind]);
        self.put(&(input.len() as u32).to_le_bytes());
        self.put(input);
    }

    fn next(&mut self, input: &[u8]) {
        self.start(b'n', input);
        for byte in 0..=255 {
            let mut parser = Parser::new();
            for &byte in input {
                parser.advance(&mut Last { call: NOTHING }, byte);
            }
            let mut last = Last { call: NOTHING };
            parser.advance(&mut last, byte);
            self.put(&last.call.to_le_bytes());
            self.put(&[(parser == Parser::new()) as u8]);
        }
    }

    fn text(&mut self, input: &[u8]) {
        assert_eq!(replaced_again(input), String::from_utf8_lossy(input));
        self.start(b't', input);
        let mut parser = Parser::new();
        for &byte in input {
            let mut last = Last { call: NOTHING };
            parser.advance(&mut last, byte);
            self.put(&last.call.to_le_bytes());
        }
        self.put(&[(parser == Parser::new()) as u8]);
    }
}

/// A converter that writes U+FFFD for each mistake
struct Replaced {
    text: String,
    was_invalid: bool,
}

impl Receiver for Replaced {
    fn codepoint(&mut self, c: char) {
        self.text.push(c);
    }

    fn invalid_sequence(&mut self) {
        self.text.push('\u{fffd}');
        self.was_invalid = true;
    }
}

fn replaced(input: &[u8]) -> String {
    let mut to = Replaced { text: String::new(), was_invalid: false };
    let mut parser = Parser::new();
    for &byte in input {
        parser.advance(&mut to, byte);
    }
    to.text
}

/// The same, but a byte that can't go on a character is read again, as the first of one, and a character that isn't
/// finished at the end is a mistake too. This gives what `String::from_utf8_lossy` does.
fn replaced_again(input: &[u8]) -> String {
    let mut to = Replaced { text: String::new(), was_invalid: false };
    let mut parser = Parser::new();
    for &byte in input {
        let some_wait = parser != Parser::new();
        to.was_invalid = false;
        parser.advance(&mut to, byte);
        if some_wait && to.was_invalid {
            parser.advance(&mut to, byte);
        }
    }
    if parser != Parser::new() {
        to.text.push('\u{fffd}');
    }
    to.text
}

/// What README.md says of the crate and of `String::from_utf8_lossy`
fn differences() {
    for (input, crate_has, lossy_has) in [
        (&b"\xc2AB"[..], "\u{fffd}B", "\u{fffd}AB"),
        (b"\xe2\x1b[A", "\u{fffd}[A", "\u{fffd}\x1b[A"),
        (b"\xf0\x80\x80A", "\u{fffd}\u{fffd}A", "\u{fffd}\u{fffd}\u{fffd}A"),
        (b"A\xe2\x82", "A", "A\u{fffd}"),
    ] {
        assert_eq!(replaced(input), crate_has);
        assert_eq!(String::from_utf8_lossy(input), lossy_has);
    }
}

fn main() {
    differences();
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 2026 };

    // Every sequence of one byte, of two, and of three whose first is at least C0 or one of three others
    cases.next(&[]);
    for a in 0..=255 {
        cases.next(&[a]);
    }
    for a in (0xc0..=0xff).chain([0x41, 0x80, 0xbf]) {
        for b in 0..=255 {
            cases.next(&[a, b]);
        }
    }
    // Of four: every second and fourth byte, and the third at the edges of its range
    for a in 0xf0..=0xf4 {
        for b in 0..=255 {
            for c in [0x7f, 0x80, 0xbf, 0xc0] {
                cases.next(&[a, b, c]);
            }
        }
    }

    // Every character, 4096 in a text
    let all: Vec<char> = ('\0'..=char::MAX).collect();
    assert_eq!(all.len(), 0x11_0000 - 0x800);
    for some in all.chunks(4096) {
        cases.text(some.iter().collect::<String>().as_bytes());
    }

    for k in 0..20000 {
        // Any bytes, and bytes from the edges
        let len = random.below(80);
        let bytes: Vec<u8> = (0..len).map(|_| random.next() as u8).collect();
        cases.text(&bytes);
        let len = random.below(80);
        cases.text(&random.edges(len));
        // A text, whole and then with up to four mistakes
        let len = if k % 100 == 0 { 2000 } else { random.below(200) };
        let mut text = random.text(len);
        cases.text(&text);
        for _ in 0..random.below(4) + 1 {
            if text.is_empty() {
                break;
            }
            let at = random.below(text.len());
            match random.below(4) {
                0 => text[at] = random.next() as u8,
                1 => text[at] ^= 1 << random.below(8),
                2 => text.insert(at, random.next() as u8),
                _ => {
                    text.remove(at);
                }
            }
        }
        cases.text(&text);
    }
    cases.out.flush().unwrap();
}
