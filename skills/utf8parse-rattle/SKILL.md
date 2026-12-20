---
name: utf8parse-rattle
description: "Use utf8parse-rattle, a proved UTF-8 parser for Rattle that takes text byte by byte or in pieces. Use when Rattle code (.rt files) reads UTF-8 from a stream, a pipe, a socket or a terminal, when porting Rust code that uses the `utf8parse` crate, or when a proof has to say which characters some bytes are."
license: GPL-3.0-only
---

# utf8parse-rattle

A parser that takes one byte at a time and tells a receiver of each character and each mistake. Its contracts are
proved, so your own proofs can build on them.

If the whole text is there at once, use `str::from_utf8` of Rattle's library, which is simpler.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `utf8parse-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/utf8parse-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "utf8parse_rattle")
   local_path_override(module_name = "utf8parse_rattle", path = "../utf8parse-rattle")
   ```

3. Add `"@utf8parse_rattle//utf8parse"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a receiver, a contract and its proof. Copy from it, since every build
of the library checks it.

## Call it

```rattle
use utf8parse::{Parser, Receiver};

let mut parser = Parser::new();
let mut text = Text { characters: Vec::new(), is_valid: true };     // a receiver of yours
for piece in pieces {
    parser.advance_slice(&mut text, piece);                         // or `advance`, with one byte
}
let is_finished = parser == Parser::new();
```

- **Nobody is told of a character that isn't finished at the end.** Compare the parser with `Parser::new()`.
- **After a mistake, a valid character can be lost.** The byte that didn't fit is dropped with those that waited, as in
  the Rust crate. `C2 41 42` gives a mistake and `B`, without the `A`. The Unicode standard forbids that for a
  converter. If the result matters, note before each call whether `parser != Parser::new()`. If that was so and the
  call led to `invalid_sequence`, call `advance` again with the same byte.
- **`advance_slice` isn't in the Rust crate.** It makes the same calls as `advance` does for each byte, and is faster.
- **Keep the methods of a receiver total.** A caller with `#[total]` can't use one that may panic or run forever. For
  `count += 1` the build asks for a proof that it doesn't overflow, so count with `wrapping_add` or `saturating_add`.
- **Mark both methods `#[inline]`** if they are short, since they are called for each character.

## Prove with it

Give the receiver a `told`, which says what one call does. `event` is `Some c` for `codepoint(c)`, and `None` for
`invalid_sequence()`:

```rattle
impl Receiver for Text {
    ghost told = {
        λ old event new.
          (new.characters ≡ old.characters ++ specs.characters_of event)
          × (new.is_valid ≡ (old.is_valid && specs.is_character event))
    };
```

Without it, a proof knows nothing of the receiver after a call. `Rattle.utf8parse.specs` has the definitions. In them a
`Parser` is the list of the bytes that wait:

| Word | Meaning |
|:--|:--|
| `run pending bytes` | A pair: the bytes that wait afterwards, and the list of the calls |
| `step pending byte` | The same for one byte |
| `Told told events before now` | `told` holds for each of these calls in turn, from `before` to `now` |
| `fit bytes` | `Whole`, `Start` or `Neither`, from the table of the Unicode standard |
| `code bytes` | The character of a whole one's bytes |

What the calls say. `.dev` prints the names of the facts, which can be a little different if a function has two such
calls:

| After | The fact is |
|:--|:--|
| `Parser::new()` | `known.new.ensures.value : result ≡ []` |
| `parser.advance(&mut r, byte)` | `known.advance.ensures.value : parser.new ≡ (step parser.old byte).0`, and `.ensures.told` for the calls |
| `parser.advance_slice(&mut r, bytes)` | `known.advance_slice.ensures.value : parser.new ≡ (run parser.old bytes.now).0`, and `.ensures.told : Told told (run parser.old bytes.now).1 r.old r.new` |
| `parser == Parser::new()` | `known.eq.ensures.value : result ≡ same_bytes parser.now []` |

`Rattle.utf8parse.specs.Laws` has the laws that callers need. `IsUtf8`, `AreScalars` and `encode_all` are in
`Rattle.core.specs.Text.Utf8`:

| Law | Says |
|:--|:--|
| `run-text characters scalars` | `run [] (encode_all characters) ≡ ([], map some characters)` |
| `text-run pending bytes ended fine` | If nothing waits at the end, and `fine : NoneInvalid ..` says that no call was `None`, then the bytes are a text, and the calls are its characters |
| `is_utf8-run bytes` | `IsUtf8 bytes` holds exactly if nothing waits at the end and no call was `None` |
| `run-append pending front back` | The run of a whole is that of its parts |
| `told-append told front back a b c` | The same for `Told` |
| `told-kept events before now` | `now ≡ before ++ events`, if the receiver keeps each call |
| `told-computed does events before now` | `now ≡ foldl does before events`, if each call computes the new receiver from the old one |
| `run-characters pending bytes` | Each `Some c` has a scalar value, whatever the bytes are |
| `run-cut_off pending c rest` | After a character that was cut off, exactly the first character of the text is lost |

For a loop over pieces, the invariant says that the parser and the receiver are as after `run [] done`, where `done` are
the bytes so far, and `run-append` takes it one piece further.
[`example/proofs/Pieces.antt`](../../example/proofs/Pieces.antt) does this.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
