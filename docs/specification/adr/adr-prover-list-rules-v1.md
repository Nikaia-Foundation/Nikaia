# ADR-prover-list-rules-v1: A Rule Over Every Element Is a Claim the Prover Proves - `all` and `any` Over Lists and Ranges

**Status:** Accepted
**Date:** December 20, 2026
**Answers:** how the prover proves a rule over all elements of a list;
[#4344](https://github.com/Nikaia-Foundation/Nikaia/issues/4344) (owner,
2026-12-20: option A, bounded quantifiers in the decidable fragment, the
invariant found and the rule derived from how the list is filled);
built as [#4264](https://github.com/Nikaia-Foundation/Nikaia/issues/4264)
**Related:** [ADR-270](adr-270.md) D30 (the checker proved sound by the
language's own prover; what it cannot yet prove is the language's work list),
D5 (every proof has a certificate a small checker reads), D6 (the
certificates exported as Alethe);
[#798](https://github.com/Nikaia-Foundation/Nikaia/issues/798) Q1 (owner,
2026-11-15: the written form `xs.all fn(x) { … }` and
`(0..<n).all fn(i) { … }`, later `any`, built when a need shows; this is that
need and this ADR is the text written with the build);
[ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D2 (owner,
2026-11-08: an element bound is only found; a written fact would hide the
prover's gap), D17 (a table's bound proved by induction);
[ADR-prover-loops-v1](adr-prover-loops-v1.md) D1-D4 (a loop is Horn clauses,
nobody writes an invariant, every invariant used is checked) and its open
point "invariants over a list's elements and other quantified facts", which
D3 below fills;
[ADR-381](adr-381.md) D1 (a pure `bool` call is a name of the prover);
[ADR-prover-stated-facts-v1](adr-prover-stated-facts-v1.md) D3 (a `sync`
function whose body is one `return e` publishes `result == e`);
[ADR-prover-opaque-values-v1](adr-prover-opaque-values-v1.md) (the census's
first class)

## 1. Question

The checker of the prover's certificates (`packages/logic-sound`) is to be
proved sound by the language's own prover (ADR-270 D30). Its census of claims
holds, after the opaque values, 27 claims that say a rule holds for every
element of a list: every entry the checker accepted is true under the
assignment, a clause holds when one of its literals does, every cited step
holds. Today these are `bool` functions with a `for` loop and an early
`return false`; ADR-381 D1 keeps them names, so the prover cannot see into
them and every such claim is left open.

The question is how such a rule is said and proved, without the ceremony
found-facts D2 refused: the program must not write facts for the prover to
believe.

## 2. How others do it

* **Dafny, Why3, SPARK, Verus** write `forall i :: 0 <= i < |a| ==> P(a[i])`
  in contracts and loop invariants. The loop invariant is written by hand;
  instantiation is by triggers (patterns) the user may have to tune.
* **The array property fragment** (Bradley, Manna and Sipma, *What's
  decidable about arrays?*, VMCAI 2006): universally quantified index
  ranges `forall i. lo <= i < hi -> P(a[i])` with `P` free of further
  quantifiers over indices and without arithmetic on the quantified index
  beyond the bounds. It is decidable: a finite set of index terms suffices
  for instantiation, so the check is complete inside the fragment.
* **Invariant inference** for such properties (Gulwani, McCloskey and
  Tiwari, 2008; the "prefix" template of array loop analyses): the
  invariant of a loop that visits `i` from `lo` upward is the property over
  the visited prefix, `forall j. lo <= j < i -> P(j)`.
* **Alethe** has the quantifier rules `forall_inst` (instantiate) and
  `sko_forall` / `sko_ex` (Skolemise) with subproofs over fresh names;
  Carcara checks them.

## 3. Decision

### D1 - A rule over every element is written with `all` and `any`, as a claim.

`xs.all fn(x) { P(x) }` over a list, `(lo..<hi).all fn(i) { P(i) }` over a
range of whole numbers, and `any` beside them, are `std` methods whose
meaning the compiler knows (#798 Q1). `xs.all fn(x) { P(x) }` means
`(0..<xs.len()).all fn(i) { P(xs[i]) }`. They return `bool` and run as
written; nothing about them is a new word of the language.

```nika
assert(got.all fn(e) { sv_entry_holds(atoms, e, a) }; message: "every accepted entry holds")
```

To the prover a written `all` or `any` is **only ever a claim to prove**: an
`assert`, a callee's `requires` at a call, a function's `ensures`. It is
never a fact taken on trust. Found-facts D2 stands as it is: where the
compiler can find a rule (D3, D4), nothing is written, and a written claim
that is not proved is reported open, so a written rule cannot hide the
prover's gap. Once proved, a claim is a fact for what follows it, like every
proved claim.

### D2 - What the prover reads is the array property fragment; beyond it is reported.

The prover reads an `all` whose body, with the bound index `i`, uses `i`
only as an index (`xs[i]`, `xs[i].field`) or in a linear comparison with
terms that do not depend on `i`, and contains no further `all` or `any`
over indices that depends on `i`. Inside this fragment the check is
complete: the instances at the index terms the query mentions decide it.

Beyond the fragment the claim is left open and the report says why, as a
Found line: arithmetic on the bound index (`xs[2 * i]`, `xs[i + 1]`), two
elements at two bound indices compared (`xs[j] <= xs[i]`, the nested form
#798 Q1 kept for a relation between two positions), an `any` under an
`all` that depends on the outer index. These are later work of the prover,
each by its own record; the written form does not change when it comes.

### D3 - The loop invariant is found: the rule over the visited prefix.

A claim `(lo..<hi).all fn(i) { P(i) }` that a loop stands before (loops D2)
gets the candidate invariant "the body over the visited prefix",
`(lo..<k).all fn(j) { P(j) }`, where `k` is the loop's counter or, for a
`for x in xs`, its position. It joins the portfolio (loops D5) and is
checked as every invariant is (loops D4): it holds on entry (the prefix is
empty), a turn keeps it (the new element satisfies `P`, the old ones are
not written), and at exit with `k == hi` it gives the claim. Nobody writes
it (loops D3).

A recursion over a list's positions is proved the same way, with the prefix
as the hypothesis for the smaller call (found-facts D17's induction).

### D4 - A list filled only by pushes that keep a rule has that rule, found.

A list whose every write is seen (found-facts D1) and whose values all come
from pushes, each proved to satisfy `P` where it is pushed, has the found
rule `xs.all P`. The rule is proposed from the claim that needs it, not
searched for every list: the `P` of an open `all` claim over `xs` is tried
at `xs`'s writes. `pop` and truncation keep it; any other write (`xs[k] =
v`, a `mut` part handed out, a call that may change `xs`, found-facts D12)
drops it, unless `v` is proved to satisfy `P` at that write. It is found,
not promised (found-facts D14), like the found rule "ascending" (#1688).

### D5 - A proved `all` gives its instance at a read; `any` gives a witness.

* A proved `xs.all P` (written and proved, or found by D3, D4) is
  instantiated at every `xs[k]` the query reads, with `lo <= k < hi`: `P(k)`
  holds there.
* A proved `any` used as a premise gives a fresh index `w` with
  `lo <= w < hi` and `P(w)`; the name is new and appears in no other
  premise.
* A goal `all` is proved by its negation: a fresh index where `P` fails.
  A goal `any` is proved by its negation, an `all` of `!P`, which is then
  instantiated as above.

### D6 - The checker's own rules are written as one `return` of an `all` or `any`.

ADR-381 D1 stays: the body of a `bool` function is not read, and no `for`
loop is read as a quantifier. A function whose body is one
`return xs.all fn(x) { … }` already publishes `result == xs.all …` by
stated-facts D3, so the census's functions are written that way:

```nika
pub fn sv_sound_all_hold(
	atoms: ref Vec[logic::SvAtom],
	got: ref Vec[logic::SvEntry],
	a: ref Vec[bigint::BigInt],
) -> bool sync {
	return got.all fn(e) { logic::sv_entry_holds(atoms, e, a) }
}

pub fn sv_clause_holds(atoms: ref Vec[SvAtom], lits: ref Vec[u32], a: ref Vec[bigint::BigInt]) -> bool sync {
	return lits.any fn(l) { sv_lit_holds(atoms, l, a) }
}
```

The names inside (`sv_entry_holds`) stay names (ADR-381 D1); the proof
needs only that the same name is instantiated at the same element.

### D7 - The certificate gains instantiation and generalisation; Alethe exports both.

A proof that uses D3-D5 needs two rules the certificate checker (ADR-270
D5) did not have: **instantiate** a proved `all` at an index term, and
**generalise** over a fresh name (a name in no premise) to conclude an
`all`, which also gives `any` its witness. The certificates outside these
proofs stay quantifier-free (`QF_LIA` and its extensions); a proof with
them is exported as Alethe with `forall_inst` and a subproof over the fresh
name (`sko_forall` / `sko_ex` where the witness is used), and Carcara checks
it (ADR-270 D6).

## 4. Consequences

* The census's 27 rule claims become provable once the checker's functions
  are written as in D6; whatever stays open is a Found line of another
  class (a relation between two positions, arithmetic on an index).
* A program can say a rule over elements in an `assert`; it is proved or
  reported, never believed. Found rules (D3, D4) keep most programs free of
  them.
* The prover's loop portfolio grows by one template (D3) and the found
  facts by one rule (D4). The certificate checker grows by two rules (D7),
  which its own soundness proof then covers.
* `std` gains `all` and `any` on lists and ranges with a closure.

## 5. What this does not decide

* Relations between two bound positions (sortedness written as a nested
  `all`, a permutation), arithmetic on the bound index, quantifier
  alternation: reported now, each a later record.
* Quantifiers over maps, sets and strings' characters.
* Reading a `for` loop in a `bool` function as a quantifier (ADR-381 D1
  stays).
* Rules in a type (an element bound as part of a list's type): found-facts
  D2 refused it and nothing here changes that.
