# ADR-associated-types-v1: A trait declares associated types, an impl fixes them, a signature names them as `I.Name`

**Status:** Accepted
**Date:** 2026-12-19
**Answers:** How does a Nikaia trait, and a described Rust trait, carry a
type that each implementing type fixes once (Rust's associated type), and how
does a signature name it? Left open by
[rust-traits-v1](adr-rust-traits-v1.md) §6; decided by the owner on
2026-12-19 ("Weg 2"), while moving winnow-grammar's runtime into Nikaia
(#3932): `ParserError` fixes `type Inner = Self`, and `AddContext` takes
`&<I as Stream>::Checkpoint`.
**Supersedes / Related:**
* [generic-traits-v1](adr-generic-traits-v1.md): a type implements a trait
  once whatever the arguments (D4), so a projection `I.Name` names one type.
  This record adds associated types beside the parameters; it changes none of
  its decisions.
* [rust-traits-v1](adr-rust-traits-v1.md): a described Rust trait is read
  from a crate description; its §6 left associated types open. D6 here adds
  them to the trait entry.

## 1. Question

A trait sometimes needs a type that is not chosen by whoever names the trait
but by each type that implements it: a stream's token, its slice, its
checkpoint. How does a trait declare such a type, how does an impl fix it,
and how does a signature use the one of a parameter?

Without it winnow's `Stream`, `ParserError` and `AddContext` cannot be
described or implemented (rust-traits-v1 §5), and a Nikaia trait such as an
iterator over its item must carry the item as a parameter that every bound
repeats.

## 2. How others do it

| Language | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `type Item;` in the trait, `type Item = u8;` in the impl, `I::Item` or `<I as Trait>::Item` in a signature, `I: Iterator<Item = u8>` in a bound | The qualified form is needed when two bounds declare the same name | from memory, not checked |
| Swift | `associatedtype Element` in the protocol, inferred or fixed with `typealias` in the conformance, `C.Element` in a signature; "primary associated types" `Collection<Int>` name one in angle brackets | Two notations for one idea | from memory, not checked |
| Scala | abstract type members `type T` in a trait, path-dependent `x.T` | Path-dependent types reach into values, beyond what is needed here | from memory, not checked |
| Haskell | associated type families, or functional dependencies on class parameters | Fundeps make the parameter list carry every such type | from memory, not checked |

What transfers: a member of the trait, fixed in the impl, named through the
parameter (Rust, Swift). What does not: Scala's projection through a value;
Nikaia projects through a type parameter only.

## 3. Options, weighed

### Option 1 — an associated type is a named trait parameter

```nika
impl[I] ParserError[I, Inner = Self] for ParseError { ... }
fn add[I: Stream[Checkpoint = C], C](cp: ref C) { ... }
```

No new concept: generic-traits-v1 D4/D5 already read a parameter off the
impl. But every function that uses the type adds a parameter, and winnow
writes the projection in nearly every signature.

### Option 2 — an associated type is a member of the trait (chosen)

```nika
trait Stream {
	type Checkpoint
	fn checkpoint(ref self) -> Self.Checkpoint
}
impl[I] ParserError[I] for ParseError {
	type Inner = Self
	...
}
fn add[I: Stream](cp: ref I.Checkpoint) { ... }
```

One new form; signatures stay short; a Rust trait maps one to one, so the
description and the lowering carry no translation.

## 4. Decision

* **D1 — A trait declares an associated type.** `type Name` in a trait's
  body, optionally bounded: `type Slice: Eq`. A trait may hold several, beside
  its methods; a name is declared once per trait. There is no default
  (Rust's defaults of associated types are not stable either).
* **D2 — An impl fixes each one.** `type Name = T` in the impl's body, where
  `T` is a type, a parameter of the impl's brackets (rust-traits-v1 D4) or
  `Self`. An impl that leaves one out, or fixes a name the trait does not
  declare, is `NK1396`, naming the trait and the name. A fixed type that does
  not meet the declared bound is `NK1164`, as for any unmet bound.
* **D3 — A signature names one through a parameter or `Self`.** `I.Name`,
  where `I` is a parameter whose bounds declare `Name`, and `Self.Name` inside
  a trait or an impl. Because a type implements a trait once
  (generic-traits-v1 D4), `I.Name` is one type. A name no bound of `I`
  declares is `NK1402`; a name two bounds of `I` declare is `NK1402` too, its
  help naming both traits (a qualified form is left open, §6). A projection
  of a concrete type (`Shelf.Name`) is the type its impl fixes.
* **D4 — A bound may fix one or bound one.** In a bound's brackets after the
  arguments, by name: `I: Stream[Token = u8]`; an impl whose fixed type
  differs does not meet it (`NK1164`). A projection may be bounded in the
  brackets where its parameter is declared: `fn f[I: Stream, I.Token: AsChar]`.
* **D5 — The ledger records them.** A trait's entry gains `types`, the names
  with their bounds; an impl's entry gains the fixed types by name. A changed
  associated type of a `pub` trait changes the package's interface like a
  changed method.
* **D6 — A described Rust trait holds them too.** The trait entry of a crate
  description (rust-traits-v1 D1) holds `types` as in D5, the Rust bound
  recorded beside it; an impl a description records (rust-traits-v1 D5) holds
  its fixed types. `nikaia describe` drafts both.
* **D7 — Lowered as Rust's.** `type Name: Bound;` in the trait,
  `type Name = T;` in the impl, `<I as Trait>::Name` for `I.Name` (always the
  qualified form, so a second trait in scope cannot change the meaning),
  `Trait<Name = T>` for D4's fixing, a `where` clause for D4's bound.

## 5. Consequences

* winnow-grammar's runtime (#3932) can describe winnow's `Stream`,
  `ParserError` and `AddContext` and implement the last two in Nikaia once
  D1-D7 and rust-traits-v1 are built.
* `NK1396` and `NK1402` are new codes, given in the build of D2 and D3.
* The build is filed as issues labelled `selfhosting`: associated types of
  Nikaia traits (D1-D5, D7); associated types of described traits (D6).

## 6. What this does not decide

* A qualified projection for a name two bounds declare (Rust's
  `<I as Trait>::Name`); refused until a program needs it.
* Generic associated types (`type Item[T]`), and defaults of associated types.
* `dyn` of a trait with associated types (rust-traits-v1 §6 leaves `dyn` of a
  described trait open as well).
