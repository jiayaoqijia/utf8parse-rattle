// Copyright 2026 The utf8parse-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use utf8parse::{Parser, Receiver};

#[path = "../../src/times.rs"]
mod times;

// The crate has no function for this.
#[inline]
pub fn slice<R: Receiver>(parser: &mut Parser, receiver: &mut R, bytes: &[u8]) {
    for &byte in bytes {
        parser.advance(receiver, byte);
    }
}

fn main() {
    times::all();
}
