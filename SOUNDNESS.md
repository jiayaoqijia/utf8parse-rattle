# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**After each byte, the receiver gets exactly the call that the definition says, or none.** That holds in every state and
for every byte, and for every receiver that fulfils its own contract. The contracts are in
[`src/lib.rt`](utf8parse/src/lib.rt), and the definition is in [`specs/Table.antt`](utf8parse/specs/Table.antt) and
[`specs/Steps.antt`](utf8parse/specs/Steps.antt).

**`advance_slice` makes the same calls as `advance` would for each byte, in the same order**, and leaves the parser in
the same state. [`src/slice.rt`](utf8parse/src/slice.rt) has it.

**A valid text gives exactly its characters. And if there was no mistake and no byte waits at the end, the text was
valid.** Valid is what Rattle's library calls `IsUtf8`: the bytes are the encodings of some characters, one after
another. These laws and more are in [`specs/Laws.antt`](utf8parse/specs/Laws.antt).

**Every `char` that the receiver gets is one**, and its shortest form is the bytes that were read. So there are no
surrogates, nothing above 10FFFF and no overlong forms.

**After a mistake, the byte that didn't fit is lost with those that waited.** This is what the Rust crate does, and it
isn't what the Unicode standard wants of a converter. The [README](README.md#after-a-mistake) has the details.

**The parser itself never panics, and always ends.** If your receiver can panic or run forever, then so can the call.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- Two functions have an `unsafe` block, which turns a number into a `char`. The build asks for a proof that it is one,
  and has it. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | Yes. Don't use it for secrets if someone can measure the time |
| Does it behave as the Rust crate does? | 5,847,696 cases give the same calls. The contracts say nothing of the crate |
| Does giving a byte again after a mistake lead to what `String::from_utf8_lossy` gives? | The oracle compares them for 80,272 texts, with the Rust crate |
| What does `Debug` print? | Nothing. It has no contract |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is about 60 lines. [`proofs/Examples.antt`](utf8parse/proofs/Examples.antt) has known cases
  that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was a build from a clean clone, without a cache from earlier builds. A later build may use one.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
