<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">utf8parse-rattle</h1>

<p align="center">
  <strong>UTF-8 byte by byte, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/alacritty/vte"><code>utf8parse</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-2%20calls%2C%20proved-brightgreen" alt="unsafe: 2 calls, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20utf8parse%200.2.2-5%2C847%2C696%20cases-blue" alt="tested against utf8parse 0.2.2: 5,847,696 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/alacritty/vte"><img src="https://img.shields.io/badge/port%20of-utf8parse-dea584?logo=rust&amp;logoColor=white" alt="port of: utf8parse" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#after-a-mistake">After a mistake</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Text comes from a terminal, a pipe or a socket in pieces, and a piece can end in the middle of a character. This parser
takes one byte at a time and remembers where it is. It tells a receiver, which you write, of each character and of each
mistake. Such code decides which bytes count as text, so a wrong case can let something through that a later check
doesn't expect. Here it is proved what the receiver is told, for every sequence of bytes and however they are cut.

```rust
use utf8parse::{Parser, Receiver};

/// Prints what a parser says of each byte.
#[derive(Drop)]
struct Printer {
    calls: String,
}

impl Receiver for Printer {
    fn codepoint(&mut self, c: char) {
        self.calls.push(' ');
        self.calls.push(c);
    }

    fn invalid_sequence(&mut self) {
        self.calls.push_str(" (invalid)");
    }
}

for bytes in [&b"caf\xc3\xa9"[..], b"\xc2AB", b"\xed\xa0\x80"] {
    let mut parser = Parser::new();
    let mut printer = Printer { calls: String::new() };
    for &byte in bytes {
        parser.advance(&mut printer, byte);
    }
    println!("{:02x?}:{}", bytes, printer.calls);
}
```

```
[63, 61, 66, c3, a9]: c a f é
[c2, 41, 42]: (invalid) B
[ed, a0, 80]: (invalid) (invalid)
```

| Claim | Basis |
|:--|:--|
| After each byte the receiver gets exactly the call that the definition says, or none. The definition is the table of the Unicode standard | **Proved** |
| A valid text gives exactly its characters, in order. If there was no mistake and no byte waits at the end, the text was valid | **Proved** |
| Every `char` is one: no surrogate, none above 10FFFF, and none from a longer form than it needs | **Proved** |
| It makes the same calls as the Rust crate, in 5,847,696 cases | **Tested** |
| `advance` is as fast as the Rust crate, or up to 1.7 times as fast. `advance_slice` is about 21 times as fast for ASCII, and 1.05 to 1.56 times for other input | **Measured**, on one machine |

The second line of the output lacks the `A`, as with the Rust crate. [After a mistake](#after-a-mistake) says why that
matters.

**Related work.** Others have proved UTF-8 in Rattle too:

- [Rattle's own library](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/str)
  has `str::from_utf8` and `utf8_chunks`, which take a whole slice. The laws here use its definition of valid UTF-8,
  `IsUtf8`. Its check is an automaton with one number for each byte, and so is this parser.
- [AnshulDesai/rjq](https://github.com/AnshulDesai/rjq/tree/a248455f8abeb69638139f10387354e9dd29180a/proved/utf8) has a
  function that replaces what isn't valid in a whole text with U+FFFD, as jq does.

This one adds the interface of the Rust crate: a parser that keeps its place between calls, and a receiver of the
caller's own. Its contracts say what happens at each byte, also after a mistake.

## Features

- **Proved from the table of the Unicode standard**, for every state and every byte.
- **Your receiver can have a contract.** It says what one call does, and the parser's contracts then say what all calls
  did.
- **Proved laws for callers**: valid texts come through, only valid texts do, and pieces can be cut anywhere.
- **What happens after a mistake is proved too**, also which character is lost.
- **`advance_slice` for many bytes**, proved to do what `advance` does with each. The Rust crate has no such function.
- **All of the Rust crate's interface.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/utf8parse-rattle.git
cd utf8parse-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/utf8parse.bin)
bazel run //tests/vector_test -- $PWD/tests/vectors/utf8parse.bin
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more. The test cases are a file of 82 MiB.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "utf8parse_rattle")
local_path_override(module_name = "utf8parse_rattle", path = "../utf8parse-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@utf8parse_rattle//utf8parse",
    ],
)
```

## After a mistake

When a byte can't go on a character, the Rust crate drops that byte together with the ones that waited. It doesn't look
whether a new character starts there. This port does the same, and it is proved:

| Bytes | The crate and this port | `String::from_utf8_lossy` |
|:--|:--|:--|
| `C2 41 42` | mistake, `B` | U+FFFD, `A`, `B` |
| `E2 1B 5B 41` | mistake, `[`, `A` | U+FFFD, escape, `[`, `A` |
| `F0 80 80 41` | 2 mistakes, `A` | 3 times U+FFFD, `A` |
| `41 E2 82`, and then the end | `A` | `A`, U+FFFD |

The proof checker computes the first three rows from the definition, in
[`proofs/Examples.antt`](utf8parse/proofs/Examples.antt), and the oracle of the tests checks both columns in Rust.

So if a character is cut off and a text follows, the first character of that text is lost. The law `run-cut_off` says
this: exactly that one is lost, with one call of `invalid_sequence` for each of its bytes, and all others come through.

The Unicode standard wants it otherwise. In [section
3.9](https://www.unicode.org/versions/Unicode16.0.0/core-spec/chapter-3/#G48534) it takes `C2 41 42` as its example. A
converter that goes on after an error has to give `A` and `B` there. One that takes a valid character away with the
mistake doesn't conform, the standard says, and is open to attacks. If you write U+FFFD for each `invalid_sequence`, you
get just what it rules out.

You can repair this outside of the parser. If a byte waited, so that `parser != Parser::new()`, and the next call of
`advance` led to `invalid_sequence`, then give the same byte again. At the end, `parser != Parser::new()` means that a
character isn't finished, which the receiver is never told. `replaced_again` in
[`tests/oracle`](tests/oracle/src/main.rs) does both with the Rust crate, and gave the result of
`String::from_utf8_lossy` for each of 80,272 texts. That is tested and not proved.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in two parts. The first is table 3-7 of the [Unicode
standard](https://www.unicode.org/versions/Unicode16.0.0/core-spec/chapter-3/#G27506), which is the grammar of [RFC
3629](https://www.rfc-editor.org/rfc/rfc3629#section-4) too. It is in
[`utf8parse/specs/Table.antt`](utf8parse/specs/Table.antt):

```
tail = (0x80, 0xbf)

table = [
    [ (0x00, 0x7f) ],
    [ (0xc2, 0xdf), tail ],
    [ (0xe0, 0xe0), (0xa0, 0xbf), tail ],
    [ (0xe1, 0xec), tail, tail ],
    [ (0xed, 0xed), (0x80, 0x9f), tail ],
    [ (0xee, 0xef), tail, tail ],
    [ (0xf0, 0xf0), (0x90, 0xbf), tail, tail ],
    [ (0xf1, 0xf3), tail, tail, tail ],
    [ (0xf4, 0xf4), (0x80, 0x8f), tail, tail ]
  ]
```

`fit bytes` is `Whole` if the bytes fit a row, `Start` if they are only the beginning of one, and `Neither` otherwise.
`code bytes` is the character, as table 3-6 has it. The second part,
[`utf8parse/specs/Steps.antt`](utf8parse/specs/Steps.antt), says what a byte does. `pending` are the bytes that wait.
`some c` stands for a call of `codepoint(c)`, and `none` for one of `invalid_sequence()`. The result is a pair: the
bytes that wait afterwards, and the calls in order.

```
judge Whole bytes = ([], [ some (code bytes) ])
judge Start bytes = (bytes, [])
judge Neither _ = ([], [ none ])

step pending byte = judge (fit (pending ++ [ byte ])) (pending ++ [ byte ])

run pending [] = (pending, [])
run pending (byte ∷ rest) = after (step pending byte).1 (run (step pending byte).0 rest)
```

```mermaid
flowchart LR
    src["<b>utf8parse/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>utf8parse/specs</b><br/>what each byte does"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>utf8parse/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

In contracts a `Parser` is the list of the bytes that wait.

| Function | Promise |
|:--|:--|
| `Parser::new`, `default` | No byte waits |
| `advance` | The receiver gets the calls of `step`, which are one or none, and the bytes of `step` wait afterwards |
| `advance_slice` | The same with `run`, so the calls are those that `advance` would make for each byte, in that order |
| `==` | It is true exactly if the same bytes wait |
| `clone` | It gives an equal parser |

Nothing here panics, and each call ends, unless a method of your receiver panics or doesn't end. Only `Debug` has no
contract.

[`utf8parse/specs/Laws.antt`](utf8parse/specs/Laws.antt) has laws for callers:

| Law | Says |
|:--|:--|
| `run-text` | A valid text gives exactly its characters, in order, and no byte waits at the end |
| `text-run` | The other way: without a mistake, and if no byte waits at the end, the bytes were a valid text, and the calls gave its characters |
| `is_utf8-run` | Both as one: exactly the valid texts pass |
| `run-append` | Bytes can come in any pieces |
| `run-characters`, `whole-encodes` | Whatever the bytes are, `codepoint` gets a `char` that has no shorter form than the bytes read |
| `run-start`, `start-short`, `start-goes_on` | What waits is always the start of a character, and at most three bytes |
| `run-invalid`, `run-cut_off` | What is lost after a mistake |
| `told-kept`, `told-computed` | What a receiver has after all calls, if it keeps them, or computes something from each |

### A contract for your receiver

The trait has a `ghost` member `told`. It relates the receiver before a call, the call, and the receiver after it. You
define it once for both methods, and `advance` and `advance_slice` promise that it holds for each call in turn. This is
from [`example`](example):

```rust
impl Receiver for Text {
    ghost told = {
        λ old event new.
          (new.characters ≡ old.characters ++ specs.characters_of event)
          × (new.is_valid ≡ (old.is_valid && specs.is_character event))
    };

    #[total]
    fn codepoint(&mut self, c: char) {
        self.characters.push(c);
    }

    #[total]
    fn invalid_sequence(&mut self) {
        self.is_valid = false;
    }
}
```

With it, the example proves a function that reads a text from pieces. It gives the characters exactly if the pieces
together are valid UTF-8. A receiver without `told` works too, and then nothing is known about it.

`#[total]` says that the method always ends. One that can panic or run forever is allowed too, but a caller that
promises to end can't use it. Note that `count += 1` needs a proof that it doesn't overflow, so a receiver that counts
uses `wrapping_add` or `saturating_add`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones of the public functions in [`utf8parse/src`](utf8parse/src), and the
  definition above. The proof checker also computes [known cases](utf8parse/proofs/Examples.antt) from it, and the laws
  tie it to the definition of UTF-8 in Rattle's library.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 241 | 142 | 686 |

That is about three lines of proof for each line of code, and 64 of those are a table. The proof checker computes all
256 rows of it in each of the eight states. Most of the proofs are the laws for callers, and the work on whole
characters in `advance_slice`.

## Design

**The states.** Eight of them say how many bytes are missing, and which ones the next can be:

```mermaid
flowchart LR
    start(("no byte<br/>waits"))
    start -- "00-7F" --> start
    start -- "C2-DF" --> one["<b>one</b> more"]
    start -- "E0" --> e0["two more,<br/>now A0-BF"]
    start -- "E1-EC, EE, EF" --> two["<b>two</b> more"]
    start -- "ED" --> ed["two more,<br/>now 80-9F"]
    start -- "F0" --> f0["three more,<br/>now 90-BF"]
    start -- "F1-F3" --> three["<b>three</b> more"]
    start -- "F4" --> f4["three more,<br/>now 80-8F"]
    three --> two
    f0 --> two
    f4 --> two
    two --> one
    e0 --> one
    ed --> one
    one --> start
    classDef at fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class one,two,three,e0,ed,f0,f4 at
    class start done
```

Every other byte is a mistake, and leads back to the start.

**One byte.** A table has one 64-bit number for each byte, with six bits for each state. A state's number is the place
of its bits, so `row >> state` has the next state at the bottom. [Per
Vognsen](https://gist.github.com/pervognsen/218ea17743e1442e59bb60d29b1aa725) describes this idea. The top byte of the
number has the bits that a first byte gives to its character, so no mask is needed for them.

**Many bytes.** `advance_slice` looks at 16 bytes at once. If all are ASCII, it tells the receiver of them without
another test. Otherwise it reads up to four whole characters with a few comparisons each. At a mistake, or near the end,
it goes on byte by byte for a while:

```mermaid
flowchart LR
    in["bytes"] --> wait{"does a<br/>byte wait?"}
    wait -- "yes" --> one["<b>byte by byte</b>"]
    wait -- "no" --> ascii{"16 bytes<br/>of ASCII?"}
    ascii -- "yes" --> all["<b>16 characters</b>"]
    ascii -- "no" --> whole{"a whole<br/>character?"}
    whole -- "yes" --> four["<b>that character</b>,<br/>four times"]
    whole -- "no" --> one
    all --> ascii
    four --> ascii
    one --> wait
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class one,all,four step
```

## API

| Part | Available |
|:--|:--|
| `Parser` | `new`, `advance`, `advance_slice`, `Default`, `Clone`, `Debug`, `PartialEq`, `Eq` |
| `Receiver` | `codepoint`, `invalid_sequence`, and `told` for proofs |

`advance_slice` isn't in the Rust crate, and here `new` is a `const fn`.

### What is missing

- A `no_std` build.
- A way to learn of an unfinished character at the end. The Rust crate has none either. Compare the parser with
  `Parser::new()`.

One detail differs: `Debug` shows the state as a number.

## Use it with an AI model

[`skills/utf8parse-rattle`](skills/utf8parse-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/utf8parse-rattle
/plugin install utf8parse-rattle@utf8parse-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/utf8parse-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Count the lines of a text that comes from a pipe, and prove that the count is right if the text is valid UTF-8.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`utf8parse/src`](utf8parse/src) | The code, with its contracts |
| [`utf8parse/specs`](utf8parse/specs) | The definition, and laws for callers |
| [`utf8parse/proofs`](utf8parse/proofs) | The proofs |
| [`example`](example) | A small program with a receiver, a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 5,847,696 cases, and compares each with what the Rust crate 0.2.2 did: the call for each
byte, or that there was none, and whether the parser is as new at the end. They are:

- all sequences of one and of two bytes
- all sequences of three bytes that start with one from C0 to FF, or with 41, 80 or BF
- sequences of four that start with F0 to F4, with every second and every fourth byte, and the third from 7F, 80, BF
  and C0
- every character, in 272 texts of 4,096 characters
- 80,000 texts: random bytes, bytes from the edges of the table's ranges, texts with long runs of ASCII and all kinds of
  characters, and the same with up to four mistakes

Each sequence and text goes through `advance`, and also through `advance_slice`: each text as a whole, and cut into
pieces of 1, 2, 3, 5, 16, 17, 63 and 100 bytes.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-seven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a new parser waits for a byte
- a byte that starts nothing is told as the character U+FFFD, and not as a mistake
- a further byte moves the bits before it five places, and not six
- a further byte loses one of its bits
- after a mistake, the parser stays in the middle of the character
- the byte of a mistake is read again if it is ASCII
- a character is told one byte too early
- `clone` forgets the bits read so far
- `==` looks only at the state
- the table takes `C0 80` for U+0000
- the table lets surrogates pass after `ED`
- the table lets `F4` start a character above 10FFFF
- the table lets `E0` start a longer form of a character
- the table gives `E9` the bits of `E8`
- `advance_slice` forgets the bytes that waited before
- `advance_slice` looks for whole characters while a byte waits
- `advance_slice` doesn't keep the bytes that wait at the end
- `advance_slice` leaves out a byte now and then
- only 15 characters are told of 16 that are ASCII
- a byte that starts nothing is left out, without a mistake
- byte 80 is taken for ASCII among 16 bytes
- `C1` is taken for the first of two bytes
- a surrogate is taken for a whole character
- a longer form of four bytes is taken for a whole character
- four bytes that stand for more than 10FFFF are taken for a whole character
- the last of four bytes isn't checked
- bytes from `C0` on are taken for further bytes

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

Nanoseconds for each byte, and the lower the better. Each text has 64 KiB. `ascii`, `cyrillic` and `han` are words of
random letters, which have one, two and three bytes. `mixed` has these and emoji in random order, and `bytes` are any
bytes. The receiver adds up the characters and counts the mistakes. `Rust` is `utf8parse` 0.2.2, compiled by rustc 1.97
with LTO. It has no `advance_slice`, so the lower half compares that with a loop over its `advance`. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too.

| Call | Input | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `advance` | ascii | **0.87** | 1.87 | 1.50 |
| | cyrillic | **2.62** | 3.12 | 2.87 |
| | han | **2.26** | 3.53 | 2.86 |
| | mixed | **5.85** | 6.09 | **5.85** |
| | bytes | **7.57** | 8.52 | 8.12 |
| `advance_slice` | ascii | **0.07** | 1.51 | 1.50 |
| | cyrillic | **2.16** | 3.44 | 3.31 |
| | han | **2.05** | 3.41 | 3.21 |
| | mixed | **5.14** | 5.80 | 5.71 |
| | bytes | **7.45** | 7.91 | 7.83 |

These are the best of 270 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. The
receiver matters for `advance_slice` with ASCII: this one only adds, and the compiler lets it add several characters at
once. With one that does more for each character, the gain is smaller. `bazel run //bench` and `cargo run --release` in
`bench/rust` time the same source.

## FAQ

### Should I use this or `str::from_utf8`?

If you have the whole text, use `str::from_utf8`. It is simpler, and made for that. This parser is for text that comes
in pieces, and for programs that go on after a mistake.

### Who uses the Rust crate?

It comes from the authors of the terminal Alacritty. Their parser of terminal sequences, `vte`, used it up to version
0.13 and has code of its own since. `anstyle-parse`, for the colours in the output of command line tools, can use it.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `utf8parse` there.

### Why are there `unsafe` calls?

Not every number is a `char`, and checking it again would take time. `char::from_u32_unchecked` doesn't check it, and
the build asks for a proof instead. There are two such calls, in `advance` and in `advance_slice`.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //utf8parse:utf8parse.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/utf8parse-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

utf8parse-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`utf8parse`](https://github.com/alacritty/vte), copyright (c) 2016 Joe Wilm, by Joe Wilm and
Christian Duerr, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
