# ADR-prover-array-terms-v1: A Value Read Out of a List Is a Term of the Solver, a Write Keeps What It Cannot Touch, and Two Lists That Index Each Other Are a Found Rule

**Status:** Accepted
**Date:** December 6, 2026
**Answers:** whether the prover may reason about a value read out of a list
at an index it does not know as a constant, and about two lists that hold each
other's positions;
[#1890](https://github.com/Nikaia-Foundation/Nikaia/issues/1890) step 3
(indexes read out of another list: array terms and the permutation pair)
**Supersedes / Related:**
[ADR-prover-walk-v1](adr-prover-walk-v1.md) D4, D5 (an element is a name of
the walk; a write to any element drops what is known of all of them; this
record narrows that drop), D7 (the facts a question gets, and the 1.2x gate);
[ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D1, D2, D11 (found
bounds on what a list holds, a shrinking end, a private function's callers'
facts) ·
[ADR-prover-loops-v1](adr-prover-loops-v1.md) D3, D4 (nobody writes an invariant; every one used is
checked);
[ADR-contracts-v1](adr-contracts-v1.md) D21 (a found rule of a type: used only once proved, never
published);
[ADR-270](adr-270.md) D5 (every proof has a certificate a small checker reads)

## 1. Question

Should the solver know a read `X[t]` as a term of its own, so that two reads at
indexes it proves equal are the same value, a write at one index keeps what is
known at the others, and a rule tying two lists together can be found and
used?

The checks it is about are the ones a binary heap and every index structure
built like it leave at run time. `packages/logic/src/sv_sat.nika` keeps a heap
of variables and, beside it, the position of each variable in the heap:

```nika
fn heap_up(mut self, start: i64) {
	let mut i = start
	let v = self.heap[i]                 // checked: nothing says start < heap.len()
	while i > 0 {
		let parent = (i - 1) / 2
		let u = self.heap[parent]
		if !self.above(v, u) { break }
		self.heap[i] = u
		self.place[u] = i                // u < place.len(): a found bound
		i = parent
	}
	self.heap[i] = v
	self.place[v] = i
}
```

Its callers pass `self.place[v]`. That is below `heap.len()` because `place`
and `heap` hold each other's positions: `heap[place[v]] == v` wherever
`place[v] >= 0`. The walk cannot say this. To it, `self.place[v]` is a name
only until any element of `place` is written (ADR-prover-walk-v1 D5), and
nothing relates an element of one list to an element of another. The found
bounds of ADR-prover-found-facts-v1 bound each list's values by a constant or
a length; they cannot say that a value read from `place` points back at
itself through `heap`.

The survey under #1890 counted 173 checked indexes in `packages/logic` whose
index is read out of another list. Most are bounded by a found fact already;
the rest are this shape (a heap, a position map, a free list, a union-find
parent array), and no rule of the walk or of the found facts reaches them.
Without a decision these checks stay, and every lowering of an index structure
pays them.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| SMT solvers (Z3, CVC5) | The theory of arrays: `select`, `store`, read-over-write, extensionality; reads made into fresh constants with congruence (Ackermann's reduction) when the arrays are not quantified | Quantified array properties (`forall i. a[b[i]] == i`) are undecidable in general; solvers instantiate them by triggers and may time out | SMT-LIB arrays theory; from memory, not checked |
| Dafny, Why3, Frama-C WP | Arrays are SMT arrays; a heap's position map is a class invariant written by the developer and checked at every method | The developer writes the invariant and its loop forms; proofs of sift loops need an invariant with the hole spelled out | from memory, not checked |
| Abstract interpretation (Astrée, IKOS) | Arrays smashed or segmented; no relation between two arrays' contents | Nothing to write, but a heap's position map is never proved | from memory, not checked |
| Rust, C++ compilers | No proof; the bounds check stays (or `unsafe`/`get_unchecked` by hand) | A check per access, or an unproved claim | rustc, LLVM behaviour |

What does not transfer: the verifiers' answer rests on an invariant the
developer writes, which ADR-prover-loops-v1 D3 rules out. The SMT answer transfers for
reads and writes at terms; its quantified part does not, because the walk asks
quantifier-free linear questions with a certificate (ADR-270 D5), and a
quantifier would leave the checker's fragment.

## 3. Options, weighed

### Option A — do nothing

The heap's checks stay; `place[v]` is never known below `heap.len()`.

### Option B — array terms, read-over-write, a found pair rule instantiated at the reads

The compiler finds that `place` and `heap` hold each other's positions and
uses it only at the reads the program makes. The developer writes nothing:

```nika
self.heap_up(self.place[v])          // proved: place[v] >= 0 → place[v] < heap.len()
```

### Option C — a written invariant

```nika
struct Heap {
	heap: Vec[i64],
	place: Vec[i64],
	assert(heap.indices().all(|p| place[heap[p]] == p); message: "place is heap's inverse")
}
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every heap pays a check per access | nothing to write, nothing proved | no compile cost | the one shape the found facts leave out | nothing to undo |
| **B** | only the bodies that read one list at another's value pay compile time | nothing to write | the walk's cost per point rises only by the reads it keeps; gated at 1.2x | a found rule as ADR-contracts-v1 D21 already allows; reads as D5's element names | a found rule unproved is just not used: checks stay, nothing is refused |
| **C** | the developer of an index structure writes a quantified rule | the developer works | as B at run time | a written rule is a contract (ADR-contracts-v1 D14); ADR-prover-loops-v1 D3 says nobody has to write one | a wrong written rule is refused, a change to it breaks callers |

Option B was chosen: D2 and D3 decide it. C is what verifiers do and what
ADR-prover-loops-v1 D3 refuses as the only way; it stays open to a program as an ordinary
written type rule, but nothing here depends on it.

## 4. Decision

### D1 — A read `X[t]` is a term of the solver.

`X` is a list that is a name or a path of the walk (ADR-prover-walk-v1 D3,
D4); `t` is any term the walk can state. The read is one node of the term arena
and one variable of the solver, numbered by `X`'s version (a new version at
every write to `X`, a method that may change it, or anything D3 of the walk
lists for `X`) and by `t` in its canonical form. Two reads of one version at
indexes the solver proves equal are equal: the solver gets the step
`t1 == t2 ⊢ X[t1] == X[t2]` only for the pairs of reads a question holds, and
the certificate names it, so the checker accepts it as one more rule of its
fragment. Facts known of a read (a found bound, a fact the walk keeps) are facts
of its variable.

This widens ADR-prover-walk-v1 D5 from an index that is a name or a literal to
any term; D5's names are the case where `t` is a name.

### D2 — A write keeps what it cannot touch.

After `X[i] = e`, `X[i]` of the new version is `e`. A read `X[j]` known before
the write is carried to the new version where the walk proves `j != i` at the
write; the others are dropped. This replaces D5's drop of every element. The
cost is bounded by the reads of `X` the walk holds at the write, and the
proof of `j != i` is a question of the walk with D7's facts and budget; where
it is not answered, the read is dropped as before.

### D3 — Two lists that hold each other's positions are a found rule of their type.

For two fields `X` and `Y` of one struct whose elements are whole numbers, the
compiler searches for the pair rule

* for every `p` in `0..X.len()`: `Y[X[p]] == p`, and
* for every `v` in `0..Y.len()`: `Y[v] >= 0` implies `Y[v] < X.len()` and
  `X[Y[v]] == v`,

when a method of the type writes the paired shape (`X[i] = u` followed by
`Y[u] = i`, in either order, with nothing between that reads either). It is a
found rule as ADR-contracts-v1 D21 says: assumed at the entry of every method of the
type, proved at every exit and before every call to a method of the same type,
proved with certificates, kept in `nikaia.proofs`, never checked at run time,
never published, never a refusal. A rule not proved is not used; the checks it
would have removed stay.

### D4 — The pair rule is used only at the reads a body makes.

The rule's quantifiers are never given to the solver. At a point of a body, the
walk instantiates it at the reads it holds: for each read `X[p]`, the fact
`Y[X[p]] == p` (when `p` is known in `0..X.len()`), and for each read `Y[v]`,
the fact `Y[v] >= 0 → Y[v] < X.len() && X[Y[v]] == v`. The new terms it makes
(`Y[X[p]]`, `X[Y[v]]`) are not instantiated again. As in
ADR-prover-found-facts-v1 D2, nothing is said beyond the values read.

A shrinking `X` keeps the rule only where it is proved again: after
`X.truncate(n)` the rule must hold for the remaining positions, which the body
gives by having moved the element out and set its `Y` entry to `-1`. This is
the step that makes the heap's `pop` keep it.

### D5 — A loop that moves one element through the pair has a found invariant with a hole.

For a loop that writes `X[i] = u; Y[u] = i` with `i` changing each turn and a
value `v` read from `X[i]` before the loop, the candidate invariant is the pair
rule except at the hole: for every position other than `i` and every value
other than `v` the rule holds, `Y[v]` is the position `v` held before the loop,
and `i` is in `0..X.len()`. After the loop, `X[i] = v; Y[v] = i` closes the
hole and the rule holds again. The candidate is checked as ADR-prover-loops-v1 D4 checks
every invariant (holds at entry, a turn keeps it, it with each way out gives
the goal) and dropped where one of the three is not proved, so nothing is
written by hand and nothing unproved is used.

### D6 — The cost is gated as the walk's facts are.

The terms of D1, the carried reads of D2 and the instances of D4 count among
the facts a question gets, under ADR-prover-walk-v1 D7's selection; they add no
second budget. `check --bounds` of the slowest tool file and of
`packages/logic` stays within 1.2x of its time before the change, counted, not
timed (`docs/measuring.md`). Where a build goes over, D2's carry and D4's
instances are cut first, nearest-connected kept, before any proof found today
is lost.

### D7 — A derived precondition may claim a read of an element (supervisor, 2026-12-07, #3441).

[ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D11 proposes claims
over a callee's arguments and their lengths, and over the receiver's fields
(its D9). A read `X[t]` as D1 makes it, where `X` is a parameter or a field of
the receiver and `t` is written in the callee's parameter names, is one more
shape of such a claim: a comparison that a call site's guard gives between the
read and a constant, a length or another argument (`self.place[v] == -1`).
The claim is proposed when every call site proves it of the list as it is at
the call. At the callee's entry it is a fact of the read's variable; a write
to `X` in the callee keeps or drops it by D2. As D11 says, it is an
obligation at every call site, never a refusal and never published, and a
function taken as a value derives none.

```nika
fn ins(ref self, v: i64) -> i64 {
	let k = self.ys[v]                   // derived: self.ys[v] == -1, both callers prove it
	let a = [5, 6]
	return a[k + 1]                      // proved
}
```

### D8 — A value of the type held in a local keeps the found rule as `self` does (supervisor, 2026-12-07, #3442).

D3 assumes the pair rule at a method's entry and proves it before each call to
a method of the same type, for `self`. A local that holds a value of the type
in any body of the package (a builder such as `sv_sat`'s `s`) is held to the
same: before each call of a method of the type on that local, the rule is
proved of the local, from the struct literal that built it (two empty lists
hold it) through every write to its fields since. In a loop that writes the
local between calls, the rule over the local is a candidate invariant,
checked as ADR-prover-loops-v1 D4 checks every invariant; the call's other facts
(`s.place[v] == -1`) come from the call site by D7. A call where the rule is
not proved leaves the rule unproved for the type, as a method exit that does
not prove it does, and the checks it would have removed stay.

### D9 — A push is a write at the old length (supervisor, 2026-12-07, #3461).

`X.push(e)` is read as D2's write `X[n] = e` with `n` the length of `X` before
the push, together with `X.len() == n + 1` after it. Every read `X[j]` the
walk holds before the push is carried to the new version without a further
question, since such a read is in range and so `j < n`. In a loop that pushes
once per step, the length's relation to the step's counter
(`X.len() == v + 1` after the push) is a candidate invariant, checked as
ADR-prover-loops-v1 D4 checks every invariant. `X.pop()` drops the read at `n - 1` and
gives `X.len() == n - 1`; the others are carried as for a push.

D7, D8 and D9 were decided by the supervisor as obvious under the language
principles (`docs/supervisor.md`, *Language decisions*): each applies a rule
this record or
[ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D11 already has to
a shape it did not name. There is no written form, and only `--bounds` pays.

## 5. Consequences

The heap in `sv_sat.nika` loses its checked index at `heap_up`'s first read
(the caller's `place[v]` is below `heap.len()` by D3 and D4, carried in by
ADR-prover-found-facts-v1 D11), and every structure built the same way (a
position map beside a list) does too, with nothing written.

The term arena gains a read node, and the certificate checker one rule (the
congruence step of D1). The walk keeps a version per list it follows, which
costs memory per point in bodies that write lists often; D6 bounds the time.

A found pair rule is one more search per struct with two whole-number list
fields that write the paired shape; types without the shape pay nothing.

The work is carried by #1890 step 3 and the build issues filed from it.

## 6. What this does not decide

* Which 48 facts a question gets when the reads of D1 compete with the walk's
  other facts: the selection rule itself is
  [#3299](https://github.com/Nikaia-Foundation/Nikaia/issues/3299).
* Other relations between lists (a list sorted, a union-find parent pointing
  to a smaller rank, a permutation without the inverse beside it): each is a
  new found rule and a new record when a body needs it.
* Extensionality (two lists equal because every element is): no check needs
  it today.
