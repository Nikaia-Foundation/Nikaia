# ADR-required-traits-v1: A trait names the traits it requires, and a bound on it gives the methods of all of them

**Status:** Accepted
**Date:** 2026-12-29
**Answers:** Can a trait require another trait, so that one bound gives the
methods of both, and what does a program read when the required `impl` is
missing? Left open by [traits-order-v1](adr-traits-order-v1.md) §6; decided by
the owner on 2026-12-29 ("Traits mit Voraussetzungen und den vier
Anforderungen an Fehlermeldungen", #6223), while moving the parser
generator's runtime into Nikaia (#5897), where `RtError` requires
`Diagnostics`.
**Supersedes / Related:**
* [traits-order-v1](adr-traits-order-v1.md): D2 lets a bound of `Ord` give
  `==` too, as a rule for these two traits. This record gives programs the
  same rule; D2 there stays as it is.
* [ADR-295](adr-295.md): D7 (`[T: A + B]`) gives the notation, D6
  (signatures only) and D18 (`NK1164`) are kept. Its §6 stays open for two
  separate bounds that declare one method.
* [rust-traits-v1](adr-rust-traits-v1.md): D1 records the required traits of
  a described Rust trait. D6 here makes the check read them.
* [generic-traits-v1](adr-generic-traits-v1.md) and
  [associated-types-v1](adr-associated-types-v1.md): what may stand in a bound
  may stand in a requirement.

## 1. Question

The error type of a parser offers the methods of `Diagnostics`, and one more,
`or`. A function over it wants to write `[E: RtError]` and call both. Without
a way to say that `RtError` requires `Diagnostics`, every such function and
every generic function that calls it writes `[E: RtError + Diagnostics]`, and
a type with `RtError` alone is refused only where it is used.

The form brings a second question. Whoever writes `impl RtError for ParseError`
may never have heard of `Diagnostics`. What does the message have to say so
that the reader knows where the demand comes from and what to write?

## 2. How others do it

| Language | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `trait RtError: Diagnostics + Named`; a bound on the trait reaches the associated items of all supertraits, transitively; a trait is not its own supertrait | A missing one is `E0277`, one error per missing trait and again for the `impl` one step up; it points at the `impl` and at the declaration, and gives no signatures. A method that both traits declare is accepted and then ambiguous at each call (`E0034`) | [Reference, Supertraits](https://doc.rust-lang.org/reference/items/traits.html); messages from a run of `rustc` |
| Swift | `protocol InheritingProtocol: SomeProtocol, AnotherProtocol`; one conformance may supply the requirements of all of them | The conformance to the inherited protocol is not visible as its own declaration | [The Swift Programming Language, Protocol Inheritance](https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/LanguageGuide/Protocols.md) |
| Haskell | `class Eq a => Ord a`; an instance needs an instance of each superclass; the relation must not be cyclic | The arrow reads as if `Eq` implied `Ord` | [Haskell 2010, chapter 4](https://www.haskell.org/onlinereport/haskell2010/haskellch4.html) |
| Go | An interface embeds others; a type satisfies it by having the methods | Two embedded methods of one name must have identical signatures; no declaration says that a type satisfies the interface | [Language specification, Embedded interfaces](https://go.dev/ref/spec#Embedded_interfaces) |

What transfers: the colon and the reach through several steps (Rust, Swift),
the refused circle (Rust, Haskell). What does not: one `impl` that supplies
the methods of several traits (Swift), because an `impl` in Nikaia owes the
methods of the trait it names and no others (ADR-295); Go's satisfaction
without a declaration, for the same reason; and Rust's one error per missing
trait.

## 3. Options, weighed

### Option A — a trait names what it requires (chosen)

```nika
trait RtError: Diagnostics {
	fn or(keep self, keep other: Self) -> Self sync
}

fn pick[E: RtError](keep a: E, keep b: E) -> bool sync {
	return a.or(b).recording()
}
```

### Option B — every function writes both bounds

`[E: RtError + Diagnostics]`, which works without any change. The pair is
repeated in each function and in each caller, and nothing ties the two traits
together at the `impl`.

### Option C — one trait with all methods

Enough where both traits belong to one author. It has no answer where the
first belongs to `std` or to another package, or where a type has the first
without the second.

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | only a trait that requires another | finds the methods and checks the `impl` | none, resolved at compile time | as `Ord` and `Eq`, written like a bound | removing it breaks programs |
| **B** | every function over the trait | nothing | none | as today | A can be added later |
| **C** | whoever needs half implements all | nothing | none | as today | splitting the trait breaks every `impl` |

**A.** The requirement stands once, where it belongs. Its price is that a
reader of `[E: RtError]` looks at the trait to see all that `E` can do, and
that a public trait that adds a requirement breaks the types that implement
it. The messages of D5 carry the first price where it is felt.

## 4. Decision

### D1 — What stands after the colon is a bound on the implementing type

`trait RtError: Diagnostics`, several joined with `+`. It is written after the
trait's own parameters, and what a type parameter's bound may name may stand
here: a trait of the program, of a package or of `std`; one with its
arguments, which may be the trait's own parameters
(`trait Cache[K]: Store[K]`); one with an associated type fixed
(`trait Bytes: Stream[Token = u8]`); a trait of the language
(`trait Key: Hash`); a described Rust trait. The shape bounds `Struct`, `Enum`
and `Fn` are not traits and are refused here (`NK1436`).

### D2 — A bound gives everything the required traits give

A type parameter bounded by a trait has the methods, the associated types and,
for a trait of the language, the operators of every trait that one requires,
through any number of steps. It also meets a bound of each of them, so
`[E: RtError]` passes its `E` on to a function that asks for `Diagnostics`.
This holds for the parameters of functions, `impl`s, types and traits alike.

### D3 — An `impl` needs the `impl`s its trait requires

`impl RtError for ParseError` is refused where `ParseError` does not have
`Diagnostics` (`NK1435`). The question is the one a bound asks (ADR-295 D18):
an `impl` anywhere in the program or in a package answers it, and a trait of
the language is answered as everywhere else, `Eq` by the type's fields. Where
the `impl` has type parameters, the required one has to hold for all types it
holds for.

Each trait keeps its own `impl`. A method of `Diagnostics` written in
`impl RtError` is refused as before (`NK1130`), and the message names the
trait it belongs to.

### D4 — No circle, and no method name twice

A trait that requires itself, directly or through others, is refused
(`NK1436`), and the message shows the whole circle.

A trait does not declare a method that a trait it requires declares, and does
not require two traits that declare the same method (`NK1437`). The bound
would have two methods of one name, and no call could say which it means. The
same trait reached on two ways is one trait and no conflict.

### D5 — What the messages say

1. **They point at the `impl` the program wrote**, never at a declaration in a
   package.
2. **They name the way** from the written trait to the missing one, every step
   of it, and show where the requirement is declared.
3. **They say what to add**, with the signatures of the missing methods.
4. **All missing traits stand in one message.** A trait missing for two
   `impl`s of one type is reported once, at the `impl` nearest to it.

```
error[NK1435]: `impl RtError for ParseError` needs `impl Diagnostics for ParseError`, which is missing.
    = note: `RtError` requires `Traced`, which requires `Diagnostics`.
    = help: Add `impl Diagnostics for ParseError { fn recording(self) -> bool sync }`.
```

At a call the bound's own trait is what the message is about: a type with
`Diagnostics` alone, passed for `[E: RtError]`, is told that it lacks
`RtError` (`NK1164`). Where it lacks required traits too, the same message
names them and the way to them. A method missing in an `impl` the program
wrote keeps its message (`NK1130`); the demand there comes from the trait the
`impl` names.

### D6 — The ledger carries the required traits

A trait's entry names the traits it requires, with their arguments, so a
package's trait behaves as one of the program. For a described Rust trait the
entry records them since rust-traits-v1 D1, and D2 to D5 apply to it. A
required Rust trait that no description declares is not checked, as a bound of
it is not.

### D7 — It becomes Rust's supertrait

`trait RtError: Diagnostics` is emitted as the same line of Rust. Nothing
exists at run time.

## 5. Consequences

* `RtError` of the parser generator's runtime is written as in the Rust it
  replaces, with one bound at each function over it (#5897).
* `NK1435`, `NK1436` and `NK1437` are new codes, given in the build.
* A package that adds a requirement to a public trait makes a breaking change.
* The build is #6223.

## 6. What this does not decide

* Two separate bounds that declare the same method, `[T: A + B]` (ADR-295 §6).
* Default bodies, and a trait as a type (ADR-295 §6).
* Whether `std` writes `Ord` with `Eq` as its requirement in place of the rule
  of traits-order-v1 D2.
* A requirement on something else than the implementing type (Rust's `where`).
* `Struct`, `Enum` or `Fn` as a requirement; refused until a program needs it.
