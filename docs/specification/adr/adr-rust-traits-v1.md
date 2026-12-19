# ADR-rust-traits-v1: A crate description describes a Rust trait, and Nikaia implements it and bounds by it under its crate path

**Status:** Accepted
**Date:** 2026-12-19
**Answers:** Can Nikaia code implement a trait of a Rust crate, and bound a
parameter by one? Asked by the owner on 2026-12-19, while moving
winnow-grammar's runtime into Nikaia (#3932, #3931): its error type must
implement `winnow::error::ParserError`, `AddContext` and
`FromExternalError`.
**Supersedes / Related:**
* [generic-traits-v1](adr-generic-traits-v1.md): a trait takes parameters, is
  named with its arguments, a type implements it once; its §6 left "implement
  or bound by a Rust crate's trait" open. This record answers that, and widens
  its D3 by brackets on the `impl` (D4 here).
* [rust-boundary-1](adr-rust-boundary-1.md): a crate is described before it is
  called (`NK2504`), the description is reviewed like code (`NK2505`),
  `nikaia describe` drafts it; its §6 left a crate's other items open. This
  record adds the trait entry to that description.
* [traits-order-v1](adr-traits-order-v1.md): `Eq`, `Ord` are the language's
  own traits, lowered to Rust's `PartialEq`/`Ord`. That built-in mapping stays
  as it is.

## 1. Question

May a Nikaia type implement a trait a Rust crate declares, and may a Nikaia
parameter be bounded by one; if so, how does Nikaia learn the trait?

Without it a Nikaia type cannot be handed to a Rust generic function that
asks for a trait (winnow's parsers ask `E: ParserError<I>`), so every library
built on a Rust crate keeps a Rust shim for its impls; that shim is exactly
the Rust the self-hosting goal (ADR-294, #125) removes. No record refuses it;
it was not decided because nothing needed it before.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Swift ↔ Objective-C | An Objective-C protocol is imported as a Swift protocol from its header; a Swift class conforms to it with `@objc` methods | The header is the description; methods outside the bridgeable types are not visible | from memory, not checked |
| Kotlin/JVM ↔ Java | A Java interface is a Kotlin interface; Kotlin implements it directly, platform types (`T!`) mark what nullability Java did not state | Nothing to write; unknowns are marked in the type | from memory, not checked |
| PyO3 (Rust ↔ Python) | Python protocols are implemented by Rust with `#[pymethods]` dunder names; the mapping table is the library's | The table is fixed, a protocol outside it needs hand code | from memory, not checked |
| cxx (Rust ↔ C++) | Both sides are declared in a bridge module; only declared items cross, a C++ class cannot implement a Rust trait except through declared shims | The bridge is written and reviewed by hand | from memory, not checked |

What transfers: the foreign side's declaration is the description (header,
class file, bridge), and only what it names crosses. What does not: Kotlin
and Swift read the foreign declaration directly; Nikaia reads a committed
description that `nikaia describe` drafts (rust-boundary-1 D2), so it reads
the same way as a described function.

## 3. Options, weighed

### Option A — no Rust traits; each library keeps a Rust shim

```rust
// crates/.../shim.rs, by hand
impl<I: Stream> ParserError<I> for ParseError { ... }
```

### Option B — the trait is described, Nikaia implements it under its crate path

```nika
impl[I: Stream + Location] winnow::error::FromExternalError[I, E] for ParseError {
    fn from_external_error(input: ref I, e: E) -> ParseError { ... }
}
```

### Option C — a Nikaia trait per Rust trait, mapped with an attribute

```nika
@rust("winnow::error::FromExternalError")
trait FromExternal[I, E] { fn from_external_error(input: ref I, e: E) -> Self }
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every package on a Rust crate pays a shim | the developer writes Rust | none | contradicts "no new Rust" | the shims stay; nothing to undo |
| **B** | only who uses a Rust trait writes its entry, drafted by `describe` | the compiler matches the methods and writes the Rust impl | none: the impl is the Rust impl | one form with described functions: crate path, entry in the description, `NK2504` when absent | an entry is removed; the impls fail at `NK2504` |
| **C** | each Rust trait gets a second Nikaia name | the developer writes and keeps the mirror trait | none | a second way to say what the description says; two names for one trait | the mirrors stay as aliases |

B decides: it is the form rust-boundary-1 already gives a described function,
applied to the trait. C's one advantage, a Nikaia name, is a `use` away under
B.

## 4. Decision

* **D1 — The trait entry.** A crate description (`contracts/<crate>.contracts`,
  rust-boundary-1 D5) may hold a trait in the form the ledger already gives a
  Nikaia trait (ADR-295 D12, generic-traits-v1 D8): `[trait."<crate path>"]`
  with `params` (parameters and their bounds) and its supertraits, and each
  method as the ordinary `fn` entry beside it, `[fn."<crate path>::<method>"]`,
  with its Nikaia `signature` (in the Part III 15.2 translation), `sync`,
  `throws`, `keeps` as for a function, the Rust signature as recorded
  (`rust = "..."`), and `default = true` where the Rust trait gives the method
  a body. The entry is reviewed and hashed like the rest of the description
  (`NK2505`).
* **D2 — Named by its crate path.** Nikaia names a described trait as it names
  a described function: `winnow::error::ParserError[I]`, or by a `use`. A
  trait no description holds is `NK2504`, with `nikaia describe` in the
  message. A described trait is a generic trait in the sense of
  generic-traits-v1: always named with its arguments (`NK1399`), implemented
  once per type (`NK1398`), a bound met by an impl with equal arguments
  (`NK1164`), its methods seen through the bound with the arguments
  substituted.
* **D3 — The impl.** `impl Trait[..] for T` with a Nikaia type `T` writes the
  trait's methods without `default = true`, and may write those with it, which
  then replace the Rust body. A missing method, an extra one, or a signature
  that differs from the entry's Nikaia signature is refused with the code
  generic traits use for the same mismatch. An impl for a type that is not the
  package's own is refused as Rust's orphan rule refuses it, at the Nikaia
  source, not in the Rust compiler's output.
* **D4 — Brackets on an impl.** An impl may declare its own parameters,
  `impl[I: Stream + Location] Trait[I] for T`, each used in the trait's
  arguments or the target; a parameter used in neither is `NK1403` (Rust
  cannot infer it: E0207). A function's own parameters are not touched by
  this: `fn f[T](x: i64)` stays accepted. This holds for every trait, Nikaia's own as well;
  it widens generic-traits-v1 D3 (an argument may now also be a parameter of
  the impl's brackets). `impl Store[T] for T` without a slot or bracket that
  declares `T` stays `NK1135`.
* **D5 — A bound by a described trait.** `[E: winnow::error::ParserError[I]]`
  is met by a Nikaia impl of D3, or by a Rust impl the description records for
  a foreign type (`[impl."<trait> for <type>"]`, drafted by `describe`). A
  Nikaia function may be called with such a bound and may hand the value to a
  described Rust function asking for the trait.
* **D6 — Names and types.** A method keeps its Rust name unless the row's
  `name` column gives the Nikaia one. A Rust type in a signature that 15.2 does
  not translate is opaque on the Nikaia side: the method receives it and may
  pass it on or ignore it, not look inside (`NK2504` names the type when the
  body tries).
* **D7 — Lowered as the Rust impl.** The emitter writes
  `impl<..> ::crate::path::Trait<..> for T` from the recorded Rust signatures,
  so the Rust side sees an ordinary impl. The built-in mapping of `Eq`, `Ord`,
  `Hash`, `Clone` stays the compiler's own.
* **D8 — `describe` drafts the entry.** `nikaia describe` drafts trait entries
  and the impls a crate gives for its traits, as it drafts functions.

## 5. Consequences

* winnow-grammar's runtime (#3932) implements `FromExternalError` and
  `Display` in Nikaia once D1-D7 are built.
* `ParserError` and `AddContext` also need associated types (`type Inner =
  Self`, `<I as Stream>::Checkpoint` in a signature); they wait for the
  associated-types decision (§6).
* The build is filed as issues labelled `selfhosting`: the trait entry; the
  impl and its brackets; the bound; `describe` drafting; associated types of
  described traits (blocked on §6).

## 6. What this does not decide

* **Associated types**, of Nikaia's traits and of described ones: how an impl
  fixes one and how a signature names a projection. A separate decision.
* `dyn` of a described trait, and a Rust trait's generic methods (a method
  with its own type parameters); an entry holding one is refused until decided.
* Implementing a Rust trait for a Rust type from Nikaia (the orphan rule
  refuses it in Rust as well).
