# ADR-generic-traits-v1: A Trait Takes Type Parameters, a Type Implements It Once, and What the Bound's Arguments Name Is Read Off That `impl`

**Status:** Accepted
**Date:** December 16, 2026 (owner, option (a) of #593)
**Answers:** whether a trait can take type parameters, `trait Map[K, V]`, so
that libraries share one interface over many types
([#593](https://github.com/Nikaia-Foundation/Nikaia/issues/593))
**Related:**
[ADR-295](adr-295.md) (a type parameter is a type in its body and a variable at
the call; a bound is `[T: Trait]`, answered from the ledger, `NK1164` where it
is not; an `impl`'s parameters are its target's slots, D4, bounded there, D20),
[ADR-traits-order-v1](adr-traits-order-v1.md) (`Eq`, `Ord` as bounds, needed
by a key parameter),
[ADR-010](adr-010.md) D13 (`Hash` as a bound),
[ADR-iterator-v2](adr-iterator-v2.md) (`Iterator` reads its element type off
`next`, and leaves `[T: Iterator]` to this question),
Part I 4.6, 4.7

## 1. Question

**Can a trait take type parameters?**

```nika
trait Map[K, V] {
    fn len(self) -> i64 sync
    fn get(self, key: K) -> V? sync
    fn insert(mut self, key: K, value: V) sync
}

fn total[M: Map[String, i64]](m: M) -> i64 {
    return m.len()
}
```

Today `trait Map[K, V]` is a parse error. A trait can only describe methods
whose types are fixed, so a library that wants to accept "a map from `K` to
`V`", "a stream of `T`" or "a store of `T`" declares one trait per element
type, or takes one concrete type. The same gap stops moving a parser's runtime
into `std`: its state, collection and interner interfaces are generic over the
element they hand out. Without an answer every shared interface is either
written per type or not written at all.

## 2. How others do it

| Language | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | generic traits `trait Map<K, V>` and associated types `type Item`; a type may implement `From<A>` and `From<B>` both; a bound names the arguments, `M: Map<K, V>` | two mechanisms for one idea, and the rule for which to choose is folklore; a type parameter only in a bound is not inferred from the `impl` unless it is an associated type | from memory, not checked |
| Haskell | multi-parameter type classes; a functional dependency `m -> k v` says the arguments follow from the type, so they are inferred | without the dependency, inference is ambiguous; the extension is opt-in | from memory, not checked |
| Swift | protocols have associated types only; *primary associated types* (5.7) let a use write `Collection<Int>` | no protocol with several implementations for one type | from memory, not checked |
| Go | generic interfaces `type Map[K comparable, V any] interface { … }` since 1.18 | used mostly as constraints; no inference from a method set | from memory, not checked |
| Kotlin, Java, C# | generic interfaces `Map<K, V>`; erased (JVM) or reified (.NET) | dispatch through the interface at run time | from memory, not checked |

What does not transfer: interfaces called at run time (JVM, .NET, Go's
interface values) — Nikaia has no `dyn` (Part I 4.7) and monomorphises every
bound, so a generic trait costs what a concrete call costs.

## 3. Options, weighed

### Option A — Generic traits, as a mechanism of the language

```nika
trait Store[T] {
    fn put(mut self, keep item: T) sync
    fn count(self) -> i64 sync
}

impl Store[T] for Shelf[T] { … }
fn fill[S: Store[String]](mut s: S) { s.put("a") }
```

Within A, two readings of how often a type may implement one trait:

* **A1 — as often as its arguments differ** (Rust): `impl From[i64] for X`
  and `impl From[String] for X`. A bound's arguments must then be written
  out, or read off the call's arguments; the `impl` does not decide them.
* **A2 — once** (Haskell's functional dependency, as a rule): a type
  implements `Map` for one argument list, so the arguments follow from the
  type and are read off its `impl`.

### Option B — One built-in `Map` trait

The compiler declares `Map[K, V]` and special-cases it. Quick, but a second
mechanism beside traits, and no library can declare `Store[T]` the same way.

### Option C — Nothing

A library declares a trait per element type, or takes a concrete type.

### Weighed

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A1** | the program that wants one interface pays only the brackets | the caller writes arguments the `impl` already knows, `keys[M, K, V](m)` | monomorphised, none | as a `struct`'s parameters | a later narrowing breaks programs with two `impl`s |
| **A2** | as A1 | the arguments are read off the `impl` | monomorphised, none | as a `struct`'s parameters; one `impl` per type and trait, as today | loosening to A1 later breaks nothing |
| **B** | every library interface but `Map` has no form | as today | none | a second mechanism | a built-in to keep forever |
| **C** | every library pays, by repetition | as today | none | as today | the ecosystem writes around it |

A2 against A1 is D2 and the direction of change: A2 lets the compiler read
what A1 makes the caller write, and a rule that is strict first can be
loosened by a later version without breaking a program; one that is loose
first cannot be tightened.

## 4. Decision

Option A2. B lost because it is a second mechanism that libraries cannot use
for their own interfaces; C because every shared interface would be written
per type, which is the repetition the language exists to take away.

### D1 — A trait takes type parameters in brackets, as a `struct` does.

`trait Map[K, V] { … }`. Inside the trait's method signatures a parameter is a
type (ADR-295 D1). A parameter may carry a bound, `trait Indexed[I: Hash]`; the
bound is met by every argument written for it (D6) and gives the signatures
nothing, since they have no body. A trait without brackets is unchanged.

### D2 — A trait with parameters is always named with its arguments.

In a bound, `[M: Map[String, i64]]`, and in an `impl`'s head, `impl
Map[String, i64] for Registry`. A generic trait named without its arguments,
with too few or too many, or a trait without parameters named with brackets,
is `NK1399`.

### D3 — An argument is a type, or a type parameter declared where the trait is named.

In a function, a parameter of the same brackets: `fn keys[M: Map[K, V], K,
V](m: M) -> Vec[K]`. In an `impl`, a parameter its target's slots declare
(ADR-295 D4, D20): `impl Map[K, V] for collections::BTreeMap[K: Ord, V]`. A
name declared in neither place is `NK1135`, as any unknown type: so an `impl`
whose target is a bare parameter, `impl Store[T] for T`, is refused.

### D4 — A type implements a trait once, whatever the arguments.

`impl Map[String, i64] for Registry` beside `impl Map[String, String] for
Registry` is `NK1398` at the second `impl`, naming the first. The rule holds
over every ledger the program reads, as the question whether a type implements
a trait does (ADR-295 D13). Because of it, a type's arguments for a trait are
a function of the type.

### D5 — A type parameter named only in a bound's arguments is read off the `impl`.

`keys(m)` with `m: collections::BTreeMap[String, i64]` binds `M` from the
argument (ADR-295 D2), finds the one `impl Map[K, V] for
collections::BTreeMap[K, V]` (D4) and binds `K = String`, `V = i64` from it.
This is the same structural walk, applied to the `impl`'s head; a parameter
neither an argument nor an `impl` binds stays as ADR-295 leaves it, written in
the call's brackets.

### D6 — A bound is met by an `impl` whose arguments equal the bound's.

`total(r)` with `[M: Map[String, i64]]` needs `impl Map[String, i64] for` the
type of `r`, or a generic `impl` whose head gives those arguments for it. A
missing `impl`, or one with other arguments, is `NK1164`; the message names
both argument lists. The same holds for the bound a trait's own parameter
carries (D1).

### D7 — Through a bound, the body sees the trait's methods with its parameters replaced by the bound's arguments.

In `total[M: Map[String, i64]]`, `m.get(k)` takes a `String` and is an
`i64?`; in `keys[M: Map[K, V], K, V]` it takes a `K` and is a `V?`. Every
other rule of a call through a bound (whether it pauses, throws, what it keeps)
is ADR-295 D8's, unchanged.

### D8 — The ledger records a trait's parameters and an `impl`'s arguments.

`trait."Map"` carries its parameters and their bounds; an `impl` is keyed with
its arguments as written, `impl."Map[K, V] for collections::BTreeMap[K, V]"`
(Part III 13.5). A consumer compares arguments after binding (D5, D6).

### D9 — It lowers to Rust's generic traits.

`trait Map[K, V]` is `trait Map<K, V>`, `impl Map[K, V] for
collections::BTreeMap[K: Ord, V]` is `impl<K: Ord, V> Map<K, V> for
BTreeMap<K, V>`, a bound `M: Map<K, V>`. Each call is monomorphised: a generic
trait costs nothing over the concrete call.

## 5. Consequences

* A library can declare an interface over the types it hands out and accept
  any type that implements it, at no cost at run time.
* A generic function names a bound's arguments once, in its brackets, and the
  caller writes none of them.
* A type cannot implement one trait for two argument lists. A program that
  wants that, Rust's `From[A]` and `From[B]`, declares two traits.
* The parser, the ledger, the bound check, the binding of a call and the
  emitter change; a bound and an `impl` head hold a type with arguments where
  they held a name. The build is
  [#593](https://github.com/Nikaia-Foundation/Nikaia/issues/593).

## 6. What this does not decide

* **Several `impl`s of one trait for one type** (A1). Loosening D4 is a later
  version of this record, asked when a program needs it.
* **An `impl` for every type**, `impl Store[T] for T`, and any `impl` whose
  target is a bare parameter: coherence across packages is not decided
  (ADR-295 section 6).
* **Associated types, default bodies, a trait as a type (`dyn`).** None has a
  spelling.
* **Parameters on the language's own traits.** `Eq`, `Ord`, `Hash`, `Clone`
  and `Iterator` take none; `[T: Iterator]` with its element type stays
  ADR-iterator-v2's open question.
* **Implementing a Rust crate's trait from Nikaia**, and bounding by one:
  [ADR-rust-boundary-1](adr-rust-boundary-1.md) covers calls into a crate.
* **A standard `Map` trait in `std`.** A library trait, decided on its own.
