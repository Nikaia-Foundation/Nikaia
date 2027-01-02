# ADR-generic-enums-v1: An Enum Takes Type Parameters as a Struct Does

**Status:** Accepted
**Date:** December 28, 2026 (supervisor, by "Obvious: the supervisor decides",
`docs/supervisor.md`, *Language decisions*)
**Answers:** whether an enum can take type parameters, `enum Outcome[E]`
([#6212](https://github.com/Nikaia-Foundation/Nikaia/issues/6212))
**Related:**
[ADR-295](adr-295.md) (a type parameter is a type in its body and a variable at
the call, D1; what binds it, D2; an `impl`'s parameters are its target's slots,
D4; bounds, D7 and D20; its §6 left generic enums open),
[ADR-generic-traits-v1](adr-generic-traits-v1.md) (the same question for a
trait),
[ADR-patterns-v1](adr-patterns-v1.md) (an enum with one variant is built by its
type's name, D31 to D34),
Part I 4.4, 4.6

## 1. Question

**Can an enum take type parameters?**

```nika
pub enum Outcome[E] { Backtrack(E), Cut(E), }

fn failed[E](error: E, final: bool) -> Outcome[E] {
    if final { return Outcome::Cut(error) }
    return Outcome::Backtrack(error)
}
```

Today `enum Outcome[E]` is a parse error, while `struct Outcome[E]` is read. A
library whose type is *one of several forms* around a value of the caller's
writes one enum per value type, or a struct with a flag in which half of the
states mean nothing. The runtime of the parser generator meets it first: a
failed rule says *go on with the next alternative* or *stop here*, and either
carries the parse's own error type.

## 2. How others do it

| Language | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `enum Outcome<E> { Backtrack(E), Cut(E) }`, monomorphised; a parameter no variant names is refused, `PhantomData` answers it | the marker is written by hand | from memory, not checked |
| Swift | `enum Outcome<E> { case backtrack(E), cut(E) }` | none for the declaration | from memory, not checked |
| Haskell, OCaml | every data type may take parameters; a parameter no constructor names is allowed | values are boxed | from memory, not checked |
| Kotlin, Java | a sealed interface with type parameters and one class per form | erased at run time, an allocation per value | from memory, not checked |
| Go | no sum types | an interface and a type switch, checked at run time | from memory, not checked |

What does not transfer: the boxed and erased representations. Nikaia
monomorphises a generic struct, and a generic enum is no different.

## 3. Options, weighed

### Option A — Generic enums, by the rules a generic struct has

The brackets stand after the name, as they do on a struct, and everything
Part I 4.6 says about a struct's parameters holds.

### Option B — Nothing

An enum stays closed over fixed types. Who needs a parameter writes a struct
with a field that says which form it is, or one enum per type.

### Weighed

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | yes: an enum without brackets is what it was | yes | yes: monomorphised | yes: struct, function, trait and enum read alike | brackets on an enum that nobody writes |
| **B** | no: every library with such a type pays | no: the reader matches a flag by hand, and no `match` is checked for its forms | yes | no: `T?` and `Result` are generic sums, and nobody can declare another | every library declares its own copies |

## 4. Decision

Option A. B lost because it leaves one kind of declaration out of a rule the
other three have, for no reason a reader could name.

### D1 — The parameters stand in brackets after the name

`enum Outcome[E] { … }`, bounds included (`enum Tree[T: Ord]`). Inside the
variants a parameter is a type (ADR-295 D1). A use names the arguments,
`Outcome[String]`.

### D2 — Building a variant binds them

The arguments of a variant bind the parameters as the fields of a struct
literal do (ADR-295 D2): `Outcome::Cut(error)` is an `Outcome[E]` for the type
`E` of `error`. A parameter the built variant does not name is filled in from
the type the place declares:

```nika
enum Either[A, B] { First(A), Second(B), Neither }

let e: Either[i64, String] = Either::First(3)
```

Where no place declares it, the expression is `NK1245`, as a call's is.

### D3 — A `match` gives a binding its type with the arguments put in

Matching an `Outcome[String]`, the `error` of `Outcome::Cut(error)` is a
`String`. Which variants a `match` has to name does not depend on the
arguments.

### D4 — `impl` and bounds are a struct's

`impl Outcome[E] { … }` and `impl Show for Outcome[E: Show] { … }`: the
parameters are the target's slots (ADR-295 D4) and carry their bounds there
(D20). Whether an `Outcome[E]` copies, compares or holds a view is answered from
its variants with the arguments put in.

### D5 — The ledger records them

An enum's entry carries its parameters beside its variants, as a struct's entry
does, so that another package reads the same type. The bounds of both are
recorded with #6222, which checks them where the type is used.

### D6 — A parameter no variant names is held as a struct's is

It is allowed and costs nothing; the compiler writes what Rust needs for it.

### D7 — It lowers to Rust's generic enum

One type per set of arguments. Nothing is boxed, and nothing is decided at run
time.

### D8 — A type with parameters may be an error, an enum and a struct alike

(December 29, 2026, supervisor, by "Obvious: the supervisor decides",
[#6262](https://github.com/Nikaia-Foundation/Nikaia/issues/6262).)
`impl[E] Error for Mode[E] { … }` stands, and such a value is thrown, passed on
and caught as any other error is. A function's error set names the type with its
arguments, `Mode[E]` where the function has the parameter `E` itself; a call
puts in what it binds, so the caller's set holds `Mode[ParseError]`. `match
error` gives a binding its type with the arguments put in (D3). Two sets of
arguments are two members of a set. The channel is the one of
[ADR-280](adr-280.md) D9, D13 and D15, with the arguments written out; a set
whose arguments a build cannot name is `"?"`, as today.

The alternative was to refuse it and have a function that can fail so return an
enum of its own, `Parsed[T, E]`. That makes every call a written `match`, where
a failure otherwise passes on without a line, and makes errors the one place
where a type with parameters is less than a type. A program that has no such
error pays nothing.

### D9 — Over an open set, `match error` names a type with parameters with its arguments

(December 30, 2026, supervisor, by "Obvious: the supervisor decides".)
A function that is given code that fails does not know that code's set: it is
settled per call ([ADR-error-sets-1](adr-error-sets-1.md) D1). An arm that takes
an error out of such a set says which one, written as the type is written
everywhere else:

```nika,ignore
pub fn alternative[O, E](mut input: In, rule: fn(mut input: In) -> O sync throws) -> O? sync throws {
    let start = input.at
    return rule(input) catch {
        match error {
            Mode[E]::Back(_) => {
                input.at = start
                null
            }
            else => throw error
        }
    }
}
```

A struct is written so too, `Slow[E] { n }`. The arm takes that type and no
other: `Mode[String]` in the set of a call that bound `E` to `ParseError` goes
to `else`. The bare name over an open set is refused with `NK2737`, whose help
writes the brackets; where the set is known, the bare name stays, and its
arguments come from the set (D3, D8). Brackets are written in a pattern only:
a value takes its arguments from what builds it, or from the type on its `let`.

The alternative was to let the bare name mean every `Mode` in the set. The
payload then has no type in the body, which is checked once for all callers;
and code lowered without its callers, as `std` is, has no arguments to write
out. A program that catches no such error pays nothing.

## 5. Consequences

* ADR-295 §6 no longer lists generic enums as open.
* Part I 4.4 says it with an example.
* The build is
  [#6212](https://github.com/Nikaia-Foundation/Nikaia/issues/6212): grammar,
  ledger, checker and emitter.

## 6. What this does not decide

* **A generic `extern` enum.** One layout per set of arguments has no name in a
  C header.
* **Variance.** ADR-295 §6 leaves it open for every generic type.
