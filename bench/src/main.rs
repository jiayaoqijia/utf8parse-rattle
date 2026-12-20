// Copyright 2026 The utf8parse-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use utf8parse::{Parser, Receiver};

mod times;

#[inline]
pub fn slice<R: Receiver>(parser: &mut Parser, receiver: &mut R, bytes: &[u8]) {
    parser.advance_slice(receiver, bytes);
}

fn main() {
    times::all();
}
