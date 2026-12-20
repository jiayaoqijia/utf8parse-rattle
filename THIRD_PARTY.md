# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `utf8parse`

Copyright (c) 2016 Joe Wilm, by Joe Wilm and Christian Duerr, under the [MIT](licenses/utf8parse/LICENSE-MIT) or
[Apache-2.0](licenses/utf8parse/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `utf8parse/src/lib.rt` | The interface of version 0.2.2, in its `src/lib.rs`: the names, the signatures, and what each function does. The fields and the eight states are as there |
| `utf8parse/src/rows.rt` | Which state follows which, in its `src/types.rs`. The table is new |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## UTF-8 elsewhere in Rattle

The [README](README.md) names other work. Nothing here is copied from it. The laws use the definition of UTF-8 in
Rattle's library.

## The definition

`utf8parse/specs/Table.antt` has the numbers of table 3-7 of the [Unicode
standard](https://www.unicode.org/versions/Unicode16.0.0/core-spec/chapter-3/#G27506), which are also those of the
grammar in [RFC 3629](https://www.rfc-editor.org/rfc/rfc3629#section-4), by F. Yergeau. It copies no text from there.

## The idea of the table

An automaton for UTF-8 that looks up each byte is known from [Björn
Höhrmann](https://bjoern.hoehrmann.de/utf-8/decoder/dfa/), and [Per
Vognsen](https://gist.github.com/pervognsen/218ea17743e1442e59bb60d29b1aa725) describes how one shift can give the next
state. No code comes from either.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
