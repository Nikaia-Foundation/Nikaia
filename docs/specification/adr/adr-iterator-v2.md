# ADR-iterator-v2: `Iterator` Is a Trait of the Language, a `for` Walks Every Type With an `impl Iterator`, the `impl` States What the Sequence Is as a Whole With `replays`, `ends` and `sized`, Each Checked or Proved, and Names With `resumes` the Errors After Which It Can Be Asked Again

**Status:** Accepted
**Date:** December 6, 2026 (owner)
**History:** the record this one replaces is archived in [`docs/history/adr`](../../history/adr/README.md): D1-D8 keep their numbers; D1 and D8 say what happens after a
throw, D9 is added (owner, 2026-12-06: *the error types decide whether a loop
goes on or ends*; the prover holds its progress promise)
**Answers:** whether a program can declare a type that a `for` walks, and how
it says whether it can be walked again, from the back, or with a known length
([#3362](https://github.com/Nikaia-Foundation/Nikaia/issues/3362), found by
the run of [#3357](https://github.com/Nikaia-Foundation/Nikaia/issues/3357):
`std`'s line walk cannot be written in Nikaia)
**Related:**
[ADR-traits-order-v1](adr-traits-order-v1.md) (`Eq` and `Ord` are traits of
the language; its §6 left `Iterator` open),
[ADR-010](adr-010.md) D13 (`Hash` and `Clone` beside them),
[ADR-chain-loop-v2](adr-chain-loop-v2.md) (a chain is one loop the compiler
writes),
[ADR-contracts-v1](adr-contracts-v1.md) D3, D29 (a claim is proved, or
refused with `NK1300`),
[ADR-contracts-v1](adr-contracts-v1.md) (a struct's rule, `assert` after its fields),
[ADR-prover-walk-v1](adr-prover-walk-v1.md) D14 (a producer states its count;
a package's own sequences state theirs the same way),
[ADR-loop-failure-v2](adr-loop-failure-v2.md) D8 (a `catch` at a loop's end
reads `resumes`),
[ADR-not-text-v1](adr-not-text-v1.md) (the error `io::lines()` resumes after),
Part I 3.3 and 4.7, Part III (`Seq[T]`, the words `ends`, `sized`, `replays`)

## 1. Question

**What does a program write so that a `for` walks a type it declares?**

```nika
struct Lines { rest: str, done: bool }

fn main() throws {
    for line in Lines(rest: "a\nb", done: false) { println(line) }
}
```

Today this is refused: a `for` walks ranges, containers and the sequences
`std` produces, and nothing a program declares. `std`'s own line walk is Rust
for the same reason (#3357). The ledger already describes a produced sequence
as `Seq[T]` with words the compiler checks: `sync`, `pauses`, `throws` for a
step, and `ends`, `sized`, `replays` for the whole. A program has no way to
say them.

## 2. How others do it

* **Rust**: `Iterator` with `type Item` and `fn next(&mut self) ->
  Option<Item>`; `IntoIterator` makes a container walkable again by handing out
  a fresh iterator; `DoubleEndedIterator` and `ExactSizeIterator` are further
  traits, and `ExactSizeIterator::len` is a promise nobody checks.
* **Swift**: `Sequence` (may be walked once) and `Collection` (walked again),
  two protocols for the one distinction.
* **Python**: `__iter__` and `__next__`; whether a second walk works is
  learned by trying it.
* **Kotlin**: `Iterator` and `Iterable`, as Rust's two traits.

Each language spends a type, or a trait, on every property of the whole.

## 3. Options, weighed

| | who pays | complexity | consistency |
| :--- | :--- | :--- | :--- |
| **A** a form of its own (a generator, `yield`) | the compiler, a new construct | a new kind of function | nothing in the language reads like it |
| **B** two traits, `Iterator` and `Iterable` (Rust, Kotlin) | the programmer learns two traits, and a third and fourth for the back end and the length | the property is a type | `Seq[T]` already says it with a word |
| **C** one trait, and the `impl` names the words `Seq[T]` already uses | the compiler checks or proves each word | one trait, three words | a declared sequence is described exactly as one `std` produces |

**C** (owner, 2026-12-06: *one trait, and the implementation states a few
facts that hold at compile time*). Complexity goes to the compiler, a program
writes only the words it claims, and they are the words the language already
uses for `io::lines()` and `scalars`.

## 4. Decision

### D1 — `Iterator` is a trait of the language, in scope everywhere

```nika
trait Iterator { fn next(mut self) -> T? }
```

`T` is read off the `impl`'s `next`: `fn next(mut self) -> str?` makes a
sequence of `str`. No associated type and no generic trait (#593) is needed.
`next` hands back the next element, or `null` once the sequence has ended;
after the first `null`, and after a throw that the `impl` does not name in
`resumes` (D9), it is not called again by anything the compiler writes.
A program that declares a trait named `Iterator` keeps its own, as with `Eq`.

`impl Iterator` is written for a `struct` or an `enum` the program declares;
any other is `NK1249`. An `impl` whose `next` is missing, takes other
parameters or does not hand back an option is `NK1130`.

### D2 — A `for` walks a value whose type has an `impl Iterator`

`for x in v` calls `v.next()` until it is `null`, and binds each element to
`x`. So do the chain steps and the consumers of Part III's `Seq[T]` (`map`,
`filter`, `take`, `skip`, `zip`, `collect`, `count`, …): such a value **is** a
`Seq[T]`, and a chain over it is one loop ([ADR-chain-loop-v2](adr-chain-loop-v2.md)).

What one step may do is read off `next`'s body, as for any function: `sync`
where it does not pause, `pauses` where it does, `throws` where it fails. A
step that throws makes the `for` a place that throws, as a call there would.
Nothing about a step is written in the `impl` head.

### D3 — The `impl` head names what the sequence is as a whole

```nika
impl Iterator for Lines replays ends sized { ... }
```

The words follow the type and are the three of `Seq[T]`, in any order, each
at most once; `resumes(…)` (D9) may stand among them. Without a word the
sequence does not have the property. Another
word there is a syntax error. Each word is a claim the compiler holds the
program to (D4-D6, D9); none is believed unchecked.

### D4 — Without `replays` a walk uses the value up; with it, a walk takes a copy

Without `replays` the value is the state of the walk: the `for` takes it, and
a second walk of the same name is `NK2702`, as for any produced sequence.

With `replays` the value is the **start** of a walk: each `for`, chain and
consumer walks a copy of it, and the value is still there afterwards, walked
as often as the program likes, as a range is. The type must therefore copy
(`Clone`, Part I 4.7: a type copies where its parts do); one that does not,
because it holds a task's handle or a lock, is `NK1249`. Copying the value is
what makes a replay correct, so nothing is left to prove.

### D5 — `ends` asks for `next_back`

With `ends` the `impl` also writes `fn next_back(mut self) -> T?`, the
element from the back end; `rev()` walks it, and both ends together meet once.
Without `ends`, `rev()` on the value is `NK2703`; `next_back` without `ends`,
or `ends` without `next_back`, is `NK1130`.

### D6 — `sized` asks for `len`, and is proved step by step

With `sized` the `impl` also writes `fn len(self) -> i64`, the number of
elements still to come, which must not pause or throw. The word is three
claims, proved like any `assert` ([ADR-contracts-v1](adr-contracts-v1.md)): refused with
`NK1300` where the compiler cannot prove them, unless the build says
`unproved-claims = "warn"` ([ADR-contracts-v1](adr-contracts-v1.md) D29), where they are checked
where they are reached.

1. `0 <= self.len()` is part of the type's rule ([ADR-contracts-v1](adr-contracts-v1.md)): it
   holds after every construction and after every method that changes the
   value.
2. A `next` that hands back an element leaves `len()` one less than it found
   it (and so does `next_back`).
3. A `next` hands back `null` exactly where it found `len()` at `0` (and so
   does `next_back`).

Each is a claim about one method's body, not about the whole walk. Where the
prover needs help the program gives it the usual way: a rule after the
struct's fields, or an `assert` in the body.

```nika
struct Countdown {
    left: i64,
    assert(left >= 0)
}

impl Iterator for Countdown sized {
    fn next(mut self) -> i64? {
        return null if self.left == 0
        self.left -= 1
        self.left
    }
    fn len(self) -> i64 { self.left }
}
```

Without the struct's rule claim 1 is not proved after a construction, and the
program is refused with `NK1300` naming it.

Once proved, `len()` is a fact: a `for` over the value takes `len()` turns, a
list collected from it has that length, `count()` is `len()` without a walk,
as a producer's `ensures_count` is ([ADR-prover-walk-v1](adr-prover-walk-v1.md)
D14).

### D7 — `std` writes its own sequences this way

A sequence `std` produces whose walk can be said in Nikaia is a type with an
`impl Iterator` in `std`, not Rust, starting with the line walk of #3357.
Its ledger entry is derived from that `impl` like any other.

### D8 — It lowers to Rust's traits

An `impl Iterator` is Rust's `impl Iterator for T { type Item = …; fn next(&mut
self) -> Option<…> }`; `ends` adds `DoubleEndedIterator`, `sized` adds
`ExactSizeIterator` with the proved `len`. A walk of a `replays` value walks
`v.clone()`. A `next` that throws makes `Item` the step's `Result`, and the
`for` the compiler writes hands its error on; after an error not named in
`resumes` the loop it writes stops asking, so a Rust iterator that would
answer again is not asked.

### D9 — `resumes` names the errors after which the sequence can be asked again

```nika
impl Iterator for Lines resumes(io::IoError::NotText) {
    fn next(mut self) -> str? throws { ... }
}
```

`resumes(…)` lists, separated by commas, variants of an error enum that `next`
throws, or a whole error type, meaning every variant of it. After such an error
the sequence can be asked for its next element; after any other error it has
ended (D1). A name in `resumes` that `next` cannot throw is `NK1130`, as is
`resumes` on an `impl` whose `next` cannot throw.

The word is a promise about progress: **after a resumable error the sequence
is past the element that failed**, so asking again gives the next element or
`null`, never the same failure for ever. With `sized` the compiler proves it as
D6 proves a step: a `next` that throws a resumable error leaves `len()` one
less than it found it. Without `sized` the prover proves that `next` changes
its state before it throws (owner, 2026-12-06): on every path that ends in a
resumable throw, a field of `self` is written, and holds a value other than
the one `next` found in it, before the throw. Lines are past their bad line
because the reading position has moved past its `\n` before the throw. Either
claim is refused with `NK1300` where it cannot be proved; nothing is checked at
run time, and `resumes` is never believed unproved.

Only a `catch` at a loop's end reads `resumes`
([ADR-loop-failure-v2](adr-loop-failure-v2.md) D8): there a handled resumable
error lets the loop go on, any other ends it. A chain step and a consumer hand
on the first error of any kind and stop, as a call does; nothing in them goes on
after a failure unasked.

`std`'s line walk (D7) is `resumes(io::IoError::NotText)`: a line that is not
text ends at its `\n`, and the next line is read
([ADR-not-text-v1](adr-not-text-v1.md)). A read that fails below the text, a
closed pipe or a device error, ends the walk.

## 5. Consequences

* A program can write the sequences it needs, and a declared sequence is
  checked by the same rules, codes and chain lowering as `io::lines()`.
* The checker learns one trait of the language and four words after an `impl`
  head; the prover gets two claims per `next`, one rule per type for `sized`,
  and for `resumes` one claim per resumable throw: the state has changed
  before it.
* `NK1130`, `NK1249`, `NK2702`, `NK2703` and `NK1300` cover every refusal; no
  new code. `resumes` uses `NK1130` and `NK1300`.
* Whether a loop goes on after a failed step is a property of the error's type,
  written once in the `impl`, not a choice each loop makes again.
* #3357 can write `std`'s line walk in Nikaia.

## 6. What this does not decide

* `[T: Iterator]` as a bound: the body would need the element type, which is
  a generic trait's question (#593).
* A trait for a value that hands out a sequence without being one (Rust's
  `IntoIterator`): `replays` covers walking a value again; a container's own
  walk stays the language's.
* Further words (`infinite`, `sorted`, …): added as a new version of this
  record when a program needs one, with the check that holds it.
