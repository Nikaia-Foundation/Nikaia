# ADR-prover-found-facts-v1: The Compiler Finds What a Program's Data Holds and What Its Functions Need and Change, and Keeps It — Never Written, Never Published

**Status:** Accepted
**Date:** November 29, 2026 (the consolidation and D15, #1790; D16, #1929; the decisions themselves October 3 to November 16, 2026); D17 recorded December 7, 2026 (#385)
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decision was reached
**Answers:** the owner's question whether the compiler should know **bounds
on the values a list holds**, who finds them, and what they cost;
[#1053](https://github.com/Nikaia-Foundation/Nikaia/issues/1053) (the facts
the walk lacks); [#1790](https://github.com/Nikaia-Foundation/Nikaia/issues/1790)
(whether a found bound's end may be a multiple of a length);
[#1929](https://github.com/Nikaia-Foundation/Nikaia/issues/1929) (whether a
callee's growth of a list is a found fact)
**Supersedes / Related:** takes the decisions on found facts from the
numbered records now in the history, with new numbers;
[ADR-prover-walk-v1](adr-prover-walk-v1.md) (the walk that reads them),
[ADR-prover-checks-v2](adr-prover-checks-v2.md) (what is done with a proof),
[ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D6 (an obligation on
outside data is not dropped) ·
[ADR-contracts-v1](adr-contracts-v1.md) D4 (a precondition is an `assert` at the top), D18 (only what is written is a contract);
[ADR-270](adr-270.md) D19-D22 (`nikaia.proofs`);
[ADR-prover-loops-v1](adr-prover-loops-v1.md) D3, D4, D13 (nobody has to write an invariant; every one used is checked);
[ADR-contracts-v1](adr-contracts-v1.md) D21 (found rules of a type)

## 1. Question

Many of the costly checks are on a value **read out of a list**:

```nika
let start = list[k]               // list is one of watched
... value[arena[start + at]] ...  // start + at: u32, checked; the index too
```

The walk knows nothing of `start`, yet the program says what is in those
lists: `watched` only ever receives `c * size` with `c < clauses`, `arena`
only `… % (2 * variables)`. Without a bound on the values a list holds, an
overflow option buys nothing - the overflow checks a walk can prove from
ordinary facts (`2 * v + 1` with `v < 2000`) are the ones LLVM already drops.

Half the index and arithmetic checks in `tools/*.nika` stayed at run time
(#1053: 3049 of 6009 proved on November 7, 2026). The solver is not what
stops them: a new engine added three sites. The facts are missing, and most
of them are in the program already:

* **A parameter no precondition bounds** (274 indexes, 282 operations):

  ```nika
  fn pick(arms: ref Vec[i64], at: i64) -> i64 {
      let mut before = 0
      while before < at {
          sum = arms[before]      // checked: nothing says at <= arms.len()
          before += 1
      }
  }
  ```

  Every caller in the package passes an `at` no larger than `arms.len()`.
  ADR-contracts-v1 D4 makes the author write `assert(at <= arms.len())` to say it.
* **A fact about one field lost at a call on `mut self`**:

  ```nika
  while r < self.rows.len() {
      self.note(1)               // only writes self.hits
      sum = self.rows[r]         // checked: the call may have changed rows
      r += 1
  }
  ```

  The walk forgets every fact about `self` at the call, because it does not
  know what `note` writes. Its body says so.

The owner's direction (2026-11-07): the programmer writes as little as
possible; the compiler derives what it can, in small pieces, stores what it
derived and uses it again. And (2026-11-08): what a list holds is **only
found**, never written for the prover to read (D2).

**What may the compiler find about a program's data and functions, from what,
and what does it keep?**

## 2. How others do it

* **Frama-C/WP and SPARK** take preconditions from the author; SPARK's flow
  analysis derives `Global` and `Depends` contracts (what a subprogram reads
  and writes) for bodies without them.
* **Infer** (bi-abduction) derives pre- and postconditions per procedure,
  bottom-up over the call graph, and stores them as specs reused by callers;
  an edit re-analyses only the changed procedures and their callers.
* **Whole-program optimisers** (LLVM's IPSCCP, GCC's IPA-VRP) propagate
  argument ranges into internal functions whose every call site they see.

For what a list holds, [ADR-prover-checks-v2](adr-prover-checks-v2.md) §2
weighs two families: the programmer writes a bound in the element type (Wuffs,
Ada, Liquid Haskell, Dafny), or the tool infers one interval per array from
every write (Astrée's smashing, Clousot's FunArray). D1 is the second.

## 3. Decision

### D1 — A list whose every write is seen has a bound on its values.

For a list bound in the body being walked (a `let`, not a parameter), the walk
keeps a lower and an upper bound that hold of **every value it holds**,
linear terms over names the body never changes. The bound is the join of
what each write puts in: a literal's items, `push`, `insert`, `resize`'s fill
value, `xs[i] = v`, and, for a list of lists, the same writes into `xs[i]`.
Each write's value is proved within the bound **at that write**, from the
facts that hold there.

The list has **no** bound if it is handed to a call that may change it (a
`mut` parameter, or a callee this program does not declare), captured by a
lambda, a task, an `overlap` branch or a `select` arm, or written by any
method not on a closed list. A value read from a list with a bound is a
number of the proof with that bound, wherever [ADR-prover-walk-v1](adr-prover-walk-v1.md) D1 reads a number: in an index,
a comparison, an arithmetic check. A binding of such a read (`let start =
list[k]`) keeps the bound, and so does a binding of an inner list (`let list
= watched[lit]`) for its values.

The bound is found flow-insensitively, before the walk, from the writes of
the whole body - Astrée's smashing, with no fixpoint. The constants a write's
value lies between come from interval propagation over the linear facts that
hold there; each end is then confirmed by the solver on a certificate the
checker accepts, and an end it does not confirm is open. Two passes find the
bounds, each reading the last one's, and a third keeps only those every write
is proved to stay within while assuming all of them - an inductive invariant.
A bound that holds only by assuming itself larger is dropped.

**A local `Array`'s literal is its first candidate** (supervisor,
2026-12-20, #4342). The first pass assumes a `let mut` `Array` bound to a
literal of constants (`[0, 1, …, 15]`, `[0; 16]`) within the least and the
most of those constants, and a `let mut` copy of it (`let mut flip = perm`,
a root of its own, which does not change `perm`) within the same. A write
that only moves the `Array`'s own items (`flip[i] = flip[j]`, `flip[j] =
t` of a `t` read out of it) is then within the bound, and the third pass
keeps it as any other: where every write is proved within it. It is the
rule ADR-377 D10 gives a `let mut` byte vector.

### D2 — A field's or parameter's list has a found bound on its values too (owner, 2026-11-08, #798 Q1).

D1's bound on every value a list holds is found, not only for a `let`, but
for a list in a **field** and a list a function receives, and an end may be a
**length of another list that never shrinks** while the bound holds
(`x < values.len()` for `atoms`, when no reachable write removes from
`values`). For a field, the bound is a found type invariant
([ADR-contracts-v1](adr-contracts-v1.md)): every write to the field anywhere in the program is
seen, as D1 sees a body's writes, and each write's value is proved within the
bound at that write. For a parameter, it is a found precondition, proved at
every caller from the caller's own facts (#1331). Built by #1397. A read takes the bound as
D1's read does; nothing is instantiated in a certificate beyond the one
value read.

The bound is **only found**. No `xs.all(|x| ...)`, no element rule and no
bound in the type is written by the program for the prover to read: a value
the compiler cannot bound stays checked where it is read, and the gap is an
issue of the derivation, visible in the measurement (owner, 2026-11-08: a
written fact hides the prover's gap). This replaces step 3 of
`docs/facts-about-data.md` and option E ([ADR-prover-checks-v2](adr-prover-checks-v2.md) §3) for element bounds.

*Widened (supervisor, 2026-11-15, #1688):* a field's list of whole numbers
may also have the found rule **ascending** (`xs[i] <= xs[i + 1]`): proved at
each push (the value is at least the last element), kept by `pop` and a
truncation, lost at any other write. A read then takes `xs[j] <= xs[k]` for
`j <= k`, so the last element kept bounds every element. Like every found
rule it is never written by the program.

*Widened (supervisor, 2026-11-16, #1688):* the end of a field's bound may
also be the length of another field's list that **shrinks**
(`limits.each() <= trail.len()`), by D2's own rule: every write is seen and
proved. A write to the bounded list is proved within the bound as before; a
shrink of the other list (`pop`, `truncate(n)`, `clear`) is a write to the
bound and keeps it only where the walk proves every element still within the
new length there (for an ascending list, its last element `<= n`, after its
own truncation). Where it cannot, the rule is lost and the reads stay
checked.

*Widened (2026-12-24, #4802):* two forms of a write keep such an end for a
**local** list.

- **A number below zero** (`number.push(-1)`), which is below every length. A
  value read is then only known to be less than the length, and is a position
  where it is proved not negative (`number[k] >= 0`).
- **A value written just before the other list grows** (`number.push(start.len())`,
  then `start.push(x)` further down the same block). It has to be at most the
  length where it is written. Nothing between the two may name the first list or
  leave the block, so nothing reads the value while it is no position yet.

*Widened (2026-12-27, #5682):* a write that only **moves the list's own
values within it** keeps the bound of every element, for a field, a parameter
and a local list: `xs[j] = w` where the same block binds `w` to an element of
`xs` (`let w = xs[i]`) and binds neither name again, `xs[j] = xs[i]`, `swap`,
`sort` and `reverse`. What is known of one position (`xs[0] < n`), and every
rule over the order (`ascending`), ends there as before. A value from
elsewhere has to be proved within the bound.

### D3 — Where D2's bound reaches: `pub` fields, ends in the same value, a list's own length (supervisor, 2026-11-08, #1397).

Three questions D2 left open, decided by its own rule, *every write is
seen and proved within the bound*:

* **A `pub` field** has a found bound when every file that can write it is
  in the build: its type is not visible outside its package, or the package
  is a program no other package imports. Otherwise code the compiler does not
  see may write it ([ADR-contracts-v1](adr-contracts-v1.md) §6), and its values stay checked.
* **An end may be another field of the same value** (`col_atoms[k][j] <
  atoms.len()`, both fields of one `self`): a found type invariant relating
  two fields, as ADR-contracts-v1's written rules do, holding when no write shrinks
  the end field and every write to the bounded one is proved below it.
* **An end may be the list's own length** (union-find: `parent.push(id)`
  with `id = parent.len()`): when nothing removes from the list, a write
  proved below the length at that write stays below it, so D2's "another
  list" includes the list itself.

The bound stays only found (D2). Decided by the supervisor as obvious under
the language principles (`docs/supervisor.md`, *Language decisions*): no
written form, nobody pays who does not ask for `--bounds`.

*Amended 2026-12-17 (owner, #3974):* `pub` means what Part I 9.2 says, and
nothing more: a field without it is visible in every file of its package, and
`pub` opens it to other packages. Three consequences:

* **The proof's reach is the package, not the file.** A found rule or a
  derived precondition is searched over every file of the package: a write
  to a field in another file of the package, and a literal of its type there,
  is checked as a method of the type would be (it keeps the rule where it
  ends), and the callers of a function in every file of the package bound
  its parameters. A file is no longer the limit of what is found; a change in
  another file asks again only what it changes.
* **A proof that rests on what another package may write is a defect of the
  package, not only a check left in.** Where an index or an operation stays
  unproved because a `pub` field of a `pub` type may be written by code
  outside the package, the build says so at that site and names the field
  (`NK1316`); the author adds a guard or handles the case, or narrows the
  field's visibility. The setting is `unproved-checks`
  ([ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D5), not a key of its
  own (supervisor, 2026-12-19, #4092): at `allow` nothing is said and the
  build pays for no second walk; at `warn`, the default (owner, 2026-12-19:
  "if `error` is to become the default, `warn` should be on early"), each
  such site is a warning; at `error`, where proofs are required, it is an
  error.
* **A field marked `pub` that no other package needs** is shown as such (a
  hint, since a library's later users are not known): narrowing it closes
  the set of its writers.

*Amended 2026-12-20 (supervisor, #4219, #4221):* the second walk that
`warn` and `error` pay for (the walk with the `pub` fields opened) is a
place of the package's graph like any other
([ADR-prover-graph-v1](adr-prover-graph-v1.md) D3), not a walk apart from
it. Measured on `packages/logic` cold, it took 147 of 236 s: it ran twice
per file (once for the report, once for the `NK1316` sites) and searched its
rules from every candidate, because it could neither read nor keep the
book's seeds. Three consequences:

* **One opened walk per file**, read by both the report and the `NK1316`
  sites.
* **It keeps its rule seeds in the book**, under a phase of its own and
  keyed by its own candidates ([ADR-contracts-v1](adr-contracts-v1.md) D21), as the closed
  walk does. That the book then also holds what the opened walk found is
  accepted (owner, 2026-12-19: proving more and fast before stable).
* **It walks again only what an opened field reaches.** A body that reads
  no field the opening changes keeps what the closed walk found for it; a
  file whose bodies read none has no walk of its own.

### D4 — Found facts across a call, and two lists found as long as each other (supervisor, 2026-11-08, #1414).

Two questions the walk left open, decided the way D2 is, *only found*:

* **Facts across a call.** The walk reads a callee's found postcondition: a
  bound on the value it returns (`find(b) < parent.len()` when every return
  is a value proved within it), derived in the callee like a frame of
  D12 and, like it, never published (D14). A call
  in a cycle (a recursive `find`) takes the bound as D1's third pass takes a
  loop's: assumed, then proved at every return under the assumption. A
  written `ensures` is read as it always was. **Of a result that may be
  `null` it holds only where it is a value** (amended 2026-12-24): of `let at
  = find(xs, 3)` the caller's walk knows `at == null || at < xs.len()`, and
  the bound alone once `at` is known to be there (`at != null`, `at ??
  return`). Held without the guard it said, on the path where the search
  found nothing, that `xs` has an element.
* **Two lists as long as each other** (`row_value[a]` beside `atoms[a]`): a
  found relation between two lists of one value or one body, holding where
  every change of the one's length is matched by the same change of the
  other's before the next read. An index proved below the one's length is
  then below the other's. Nothing is written for it.

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): a derivation, no written form.

### D5 — Found bounds on what a map holds, and on each element a call returns (supervisor, 2026-11-08, #1431).

Two places D1 and D2 did not name, decided by their rule, *every write is
seen and proved within the bound*:

* **A map's values and keys** have a found bound as a list's values do
  (D1 for a `let`, D2/D3 for a field or a parameter): every `insert` and
  every write through an entry is seen and proved within the bound where it
  stands. A read `m.get(k) ?? d` is within the bound when `d` is; a read that
  leaves by `?? continue` or `?? return` is within it as it stands.
* **Each element of a list a call returns** has a found bound as D4's
  returned value has: the callee's every return is a list whose elements
  are proved within it (D1 in the callee's body), never published (D14). A `for x in f(...)` binding and an element read of the result take
  it as a read of a `let` list does.

The bound stays only found (D2). Decided by the supervisor as obvious under
the language principles (`docs/supervisor.md`, *Language decisions*): a map
is a container as a list is, a returned list a value as D4's is; no written
form, nobody pays who does not ask for `--bounds`.

### D6 — A list found a fixed multiple of another's length, and the relation through a returned list (supervisor, 2026-11-08, #1414).

D4's second bullet, widened by its own rule:

* **A fixed multiple.** `lit_clauses.len() == 2 * atoms.len()`: a found
  relation `a.len() == c * b.len()` for a whole-number constant `c` of at
  least 1, holding where every change of `b`'s length by one is matched by a
  change of `a`'s by `c` before the next read. D4's *as long as* is `c = 1`.
  An index proved below `c * b.len()` is then below `a.len()`, and one below
  `b.len()` is below `a.len()`.
* **Through a returned list.** A free function that builds a list in a local
  and returns it (or a value holding it) carries the relations, and the
  element ends of ADR-contracts-v1 D21, that hold at every return to its callers, as
  D4 carries a bound on a returned value: found, never published.

Ends of an element of a list of lists (`col_atoms[c][i] < atoms.len()`) are
D7's.

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): the same derivation as D4, no
written form.

### D7 — A field's list of lists has a found bound on the values of every inner list (supervisor, 2026-11-09, #1470).

D1 already counts the writes into `xs[i]` of a list of lists as writes of
`xs`, and gives one bound to every value of every inner list; D2 finds D1's
bound for a field and a parameter, and D3 lets its end be another field of
the same value. Together they decide `col_atoms[c][i] < atoms.len()`: a
found type invariant on the field `col_atoms`, holding when every write into
any inner list (`self.col_atoms[c].push(x)`, `self.col_atoms[c][i] = x`, a
pushed or assigned whole inner list whose own values are proved within it)
is seen and proved within the bound where it stands, and no write shrinks
`atoms`. A read `self.col_atoms[c][i]`, a `for a in self.col_atoms[c]`
binding and a `let` of either take the bound as D1's read does.

A bound on values a table computes from its own values, which no write of
D1's kind proves, is D17's; D6 named it here by mistake.

Decided by the supervisor as the reading of D1, D2 and D3 together
(`docs/supervisor.md`, *Language decisions*): only found, no written form.

### D8 — A found relation of a call's result to its arguments (supervisor, 2026-11-10, #1516).

D4 finds a bound on the value a callee returns against a length
(`find(b) < parent.len()`). The same derivation finds a *relation* of the
result to the callee's arguments: a linear inequality between the returned
value, the integer arguments and the lengths of the list and string
arguments (`skip_blanks(cs, from) >= from`, `next(cs, i) <= cs.len()`),
holding when it is proved at every return of the callee's body. At the call
the arguments are put in for the parameters, and the walk takes the relation
as a fact about the result, as D4's bound is taken. A recursive callee
takes it as D4 does: assumed, then proved at every return under the
assumption. It is only found and never published (D14); a written
`ensures` is read as it always was.

*Amended 2026-12-24 (#4790):* what a call gives, found or written, holds where
the call has returned and nowhere else. It may speak of the arguments too
(`x >= 0` of a callee that asserts it), so a question is handed it only where
the call has returned on its path: not past an `&&`, a `??` or a branch that
may have passed the call over.

*Amended 2026-12-24 (#4841):* an `assert` may be proved by such a relation: a
claim the compiler has the fact for is not refused. The claim prover searches
none itself; what the bounds walk finds is handed to it, and the claims still
open are asked once more. A relation may rest on a claim still open: it speaks
of a call that has returned, so of claims reached before the one asked. Were a
claim proved so false, take the first one a run reaches: every claim before it
held, so did what was found from them, and its proof stands. A relation of
another package's function proves no claim (`NK1263`).

*Amended 2026-12-24 (#4791):* of a function that calls itself, also through
others of its file, a relation may have a constant beside it. For a
whole-number argument `p`, a constant `T` the body compares it with (the first
value past the limit) and the largest number `r` it hands back as written,
three are tried: `result + p <= T + r` where `p <= T`, `result + p <= T - 1 + r`
of every `p` (a limit that throws), and `result <= p + r` where `p >= 0`. The
constants are fixed before the rounds, which only drop a relation, so they end
as before; at most four are tried of an argument. A call inside the value
handed back is a number of its own (`return 1 + down(d - 1)`), and a relation
left open past a loop is itself a candidate of that loop's invariant.

*Amended 2026-12-24 (#4792):* a `match` or an `if` handed back is a return in
each of its arms, with what holds there: `return match x { 0 => 0, else => t }`
says what the two `return`s say. The height of a value whose type reaches
itself (ADR-recursion-depth-v1 D2) is one more result: at most that of a
parameter, or with a depth and a constant as above. A claim on a parameter's
height (D11) is tried with the limits of the file's readers, at most four.

*Amended 2026-12-25 (#4793):* the height is one number for all types that reach
each other (`Value` and `Member`), and a list, a map or an option has the
greatest height of what it holds. It counts the values of one type of such a
round, where every way round passes it, and of each of them otherwise. A list
literal, `push`, `insert` and `extend` raise a list's height to at most the
greater of the two; `pop`, `remove`, `truncate` and `clear` leave it no higher;
a `for`, an index and `get` hand it on. Another change of a value forgets it.
What a call is found to give of its result's height holds where the call has
returned, also past a `catch` whose handler leaves. Once the rounds are settled,
a height with no upper end is looked for again with what they found, until none
is new: a reader's `512 - depth` gives the function that calls it with `0` its
`512`. A type that may hold what the walk does not see (a function, a type
parameter, a type of another package) has no height.

Which relations are tried is the walk's: those its [ADR-prover-walk-v1](adr-prover-walk-v1.md) D1 queries at the call
sites need (the result against an argument it is compared with, against
the lengths it indexes), not every one that holds.

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): D4's derivation with the
arguments in the fact, no written form.

### D9 — A method is read as a free function, and a term's type is its range when nothing narrower is found (supervisor, 2026-11-15, #1531).

Three places where #1531 found the walk stopping short of its own rules,
decided by them:

* **A method's found facts.** D4, D5, D6 and D8 read a method as they read
  a free function, with `self` as one more argument: a bound on what it
  returns, the element ends of a list it returns, and a relation of its result
  or of `self`'s fields to their values at the call (`self.var_col.len()` one
  more after `new_var`, its result equal to the old length) are found at every
  return and carried to the caller, never published (D14).
* **Derived preconditions over `self`.** D11's claims over a callee's
  arguments include claims over the receiver's fields and their lengths
  (`i < self.heap.len()` for `heap_down`, `self.heap.len() > 0` for `pop`),
  gathered and asked at each call site as D11 asks the others; the same limits
  hold (no `pub` method another package can call, none taken as a value).
* **A term's type is its range.** [ADR-prover-walk-v1](adr-prover-walk-v1.md) D8's last resort, *the operand's type when
  nothing narrower is found*, holds for every term of the walk, not only for
  a product's operands: a field read `limit.cases` is an `i64`, so after
  `if x >= limit.cases { return }` the walk knows `x <= i64::MAX - 1` and the
  overflow check of `x + 1` is proved.

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): each is a rule of D4, D11 or [ADR-prover-walk-v1](adr-prover-walk-v1.md) D8 applied where it already reads, no written form, nobody pays who
does not ask for `--bounds`.

### D10 — A whole-number field of a call's struct result carries the callee's found facts (supervisor, 2026-11-16, #1557).

D4, D8 and [ADR-prover-walk-v1](adr-prover-walk-v1.md) D8 find facts of a whole-number result; a result that is a
struct carries none, so `let e = error_of(cs, at); e.offset - 1` stays
checked though every return of `error_of` builds `E { offset: ... }` from a
value proved at least 1 (#1557). Each whole-number field of a struct literal
at a return is read as D4, D8 and [ADR-prover-walk-v1](adr-prover-walk-v1.md) D8 read a returned value: a bound against
a length, a relation to the arguments, an interval, holding when it is proved
at every return of the callee's body (a return that builds the struct
otherwise than by a literal, or returns another struct value, gives that
field nothing). At a `let` bound to the call the walk takes them as facts of
`e.field`, a name of the walk as [ADR-prover-walk-v1](adr-prover-walk-v1.md) D4 makes it, and keeps them until what [ADR-prover-walk-v1](adr-prover-walk-v1.md) D4
lists for that path. They are only found and never published (D14),
and a method's struct result is read the same way (D9).

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): D4 and D8 applied to the
fields of the value returned, no written form.

### D11 — A function no other package can call takes, as facts, what all its callers in the package prove about its arguments.

For a function that is not `pub` (or whose package is a program), the walk
gathers at each call site the facts it holds over the arguments, in the
callee's parameter names and their lengths (`at <= arms.len()`,
`0 <= at`), and proposes as the callee's **derived preconditions** the claims
every call site proves. A claim is proposed from the shapes the walk already
reads: a comparison between an argument and a length or a constant at the
call site, and the facts a call site's guard gives. Each is then a fact at the
callee's entry, as a written `assert` at the top is (ADR-contracts-v1 D4), and an
obligation at every call site, asked like any other claim (ADR-prover-loops-v1 D4). A
function taken as a value (a lambda, a function pointer) has call sites the
walk does not see and derives none. A derived precondition is never a
refusal: a caller that does not prove it removes it, and the checks it would
have removed stay.

A method called on `self` in an `impl` block of the type itself which defines
a method of that name is that method. Such a call is not one that another
file's method of the same name has to reckon with.

*Widened (supervisor, 2026-11-15, #1673):* the length side of a proposed
claim may be a linear term of one length and constants, `c * xs.len() + d`
with `c` and `d` constants the walk knows (`l < 2 * value.len()`,
`at <= xs.len() - 1`), when every call site proves that term. The callee then
reads the claim like any written `assert` of the same shape, so
`xs[l >> 1]` under `l < 2 * xs.len()` and `0 <= l` is proved.

*Widened (supervisor, 2026-11-16, by the language principles: the owner's
direction that the compiler derives what it can; 132 sites in private
functions stayed checked because the proposals took too few shapes):* a
proposed claim may also be

* over a **field path of a parameter** and its length (`p.order`,
  `p.walked`, `p.order.len()`), read through `ref` and `mut` parameters and
  `self`, when the callee's own frame (D12) does not write that path before the
  read;
* **a divisor that is not zero** (`g != 0`), and **a list that is not empty**
  (`xs.len() >= 1`);
* **an integer step that cannot overflow**: `0 <= x` and `x < c * xs.len() + d`
  as in the widening above, so `x + 1` and `x - 1` are proved under it.

Each is proposed only when every call site proves it, and is a fact and an
obligation like any other derived precondition; nothing else in D11-D14
changes.

*Widened (2026-12-27, #5682):* a claim over a list's elements is proposed for
a parameter taken `mut` too. It holds at the function's entry; what the body
writes afterwards ends it, or keeps it, as D2 says of any list.

*Changed by [ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D6:* a caller that fills a parameter with data from
outside the program and does not prove a derived bound of an index on it is
refused, `NK1302`.

*Widened (supervisor, 2026-12-07, #3386, built under #3454):* derived preconditions and a
type's found rules settle to a fixed point over the package, as frames do
(D12). When a callee's derived precondition or a type's found rule changes
after a caller was walked, that caller is walked again with the new facts,
and what it now proves at a call site is added to what it proved there
before instead of being intersected with it. Every walk starts from facts
that hold, so each answer holds and the answers only grow; the walk goes on
in rounds until no proposal changes, and the order in which functions are
walked does not change the result. Every derived precondition left at the
end is still an obligation at each call site, asked against the final facts,
and one that does not hold is removed as above. The rounds are bounded by the
number of functions in the package's call graph.

*Widened (#3634, part of #1840):* a signed whole-number parameter the body
divides by a positive literal (`/` or `%`, the parameter anywhere in the
dividend) is proposed `0 <= p`. Where every call site proves it, the
parameter is **never negative in the body** for the lowering too, as a
counter is, when it is not taken `mut` and the body binds its name nowhere
again (a `let`, a `for`, a pattern, a lambda's parameter): a division of a
sum or product of such values by a positive literal is then written as the
unsigned twin's, which gives the same quotient and remainder.

*Widened (#5218):* a call inside a lambda is a call site like any other. The
walk goes through the lambda's body where the lambda is made, with the facts
that hold there: nobody else changes a name it reads while it lives (a number
is copied, a list lent or taken, `NK2305`, `NK2101`). What the lambda itself
changes is forgotten first, since an earlier run may have changed it. Its
parameter over a list or a range carries what a `for` binding over the same
carries; without that it has only its type. Nothing found inside it is known
past it. A task and a `select` arm are not walked, and a call in one still
proves nothing.

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*).

*Widened (supervisor, cleanup lane, 2026-12-13, #3626):* a parameter read as
the **dividend of `/` or `%`, or shifted right**, proposes `0 <= x`, so that a
division by a power of two whose dividend is proved not negative lowers to a
shift (spectral-norm's `den(i, j)`, called only with `2 * k` and `2 * k + 1`
for `k` in a range from 0). It is proposed, proved and removed like the other
shapes; a caller that does not prove it leaves the division as it is. Decided
as obvious on the same grounds as the widenings above: a new shape for a
claim the walk proposes, no new rule and no new refusal.

*Widened (#5220):* a parameter a loop starts at proposes `0 <= p`, where `p`,
or `p` plus a constant not below zero, is the start of the range a `for` walks
(`for k in from..<items.len()`) and an index in the body reads the loop's
binding. The range's end bounds `k` above, so nothing else is proposed for the
start. A counter a `let mut` starts at the parameter (`let mut at = from`) and
a `while` counts up has the claims of the counter already (#1516). Obvious on
the same grounds: a new shape for a claim the walk proposes, no new rule and no
new refusal.

*Widened (#5955):* a sum of a parameter and a constant proposes the same claims
whichever side the constant stands on: `1 + from` asks what `from + 1` asks, as
an integer step, in an index and at a counter's or a loop's start. Obvious on
the same grounds.

*Widened (#5956):* a position a constant is taken from a parameter for, `p - k`
with `k` above zero, proposes `k <= p`, where it is an index (`items[from -
1]`), a cut's start, the start of a range a `for` walks whose binding an index
reads (`for k in from - 1..<items.len()`), or the start of a counter an index
reads (`let mut at = from - 1`). A parameter of an unsigned type proposes it
too. At most four such claims are asked of one function. Obvious on the same
grounds.

*Widened (#5878):* a list parameter, or a list on a path of fields from one,
read at a fixed place `k` above zero (`marks[1]`) proposes `k < marks.len()`.
Only the largest such place of one list is proposed, and the smaller ones follow
from it; `0 < marks.len()` is proposed beside it as before, where the body reads
the first or the last place, so that `marks[0]` keeps its proof where a caller
proves no more. At most four such claims are asked of one function. An
`Array`'s length is in its type and asks nothing. Obvious on the same grounds.

*Widened (#5221):* a relation of two lengths, `a.len() <= b.len()`, where an
index into `b` is bounded by `a.len()`: `flags[k]` in `for k in
0..<items.len()`, or under a comparison of `k` with `items.len()` or with a
`let` of it. Each of the two is a list parameter, a list on a path of fields
from one that is not `mut`, or a field of a method's `self`; two fields of
one value are left to the rules of its type (D3, D4). An index `c * k + d` with
constants `c` above one and `d` proposes the multiple of D6, `c * a.len() <=
b.len()`, where that proves it (`flags[2 * k + 1]`). Only a pair an index asks
for is proposed, at most four of one function. Where the body changes the length
of either list, the claim holds up to that change. At a call, a list another
call hands straight on (`both(items, marks(items))`) is as long as D4 finds that
call's result, as a `let` of it would be. Obvious on the same grounds.

### D12 — What a function may change is derived from its body.

For every function the walk derives its **frame**: the paths it may write
through its `mut` parameters and `mut self` (a field, a field's length, an
element), by its own assignments and by the frames of what it calls, over the
call graph to a fixed point; a call the walk cannot resolve writes
everything. At a call, the walk forgets only the facts about the paths in the
callee's frame. A frame changes no meaning and no check; it only keeps facts
the walk now throws away. *Narrowed by D16:* a found relation of a length in
the frame to its value before the call is a fact again after it.

**A field written past an element or a call** (amended 2026-12-24): the body's
paths end at the list whose element is reached, so `h.walks[i].at = -9` names
`h.walks` and no field of `Walk`. The found rules over `Walk.at` are asked for
nowhere there, so they are not taken as holding in the package; a write of one
element of such a field's list ends only the rules over its elements. Only the
type of the field written loses its rule, where that type can be told.

*Widened (2026-12-27, #5682):* a frame says of a list's elements whether the
body only moves them within the list (D2). At a call, the caller then keeps
what it knows of every element, and a type's rule over them holds on. A list
handed as a cut (`f(self.items[0..<n])`) is written through the cut, and the
frame is asked for the list it is a cut of.

**The frame of a function in another file** (amended 2026-12-26, #5217): each
file derives the frames of its own functions once, for every other file of
the package, without the other files or the checker's types. A call it cannot
resolve there (a third file's function) writes everything it is handed. A
method taken by its name (`push`, `sort`) counts as the list's only while no
file and no ledger declares one of that name that changes more; else the
function writes all it takes `mut`.

### D13 — A derived fact is kept, not searched again.

A derived precondition's obligations and a frame's uses are claims like any
other: their answers are kept in `nikaia.proofs` (ADR-270 D19-D22), checked
when read, written by a normal build and compared under `--locked`. The
proposals themselves are cheap and read off the source in each build; what is
kept is what costs, the proofs. An edit to a callee or a caller changes the
claims it asks and so the entries it uses; nothing else is searched again.

### D14 — Derived is not promised.

A derived precondition or frame is never published in the ledger, never
checked when the program runs, and never part of a function's contract
(ADR-contracts-v1 D14): a `pub` function's preconditions are the ones its author
writes. `--asserts` and `--bounds` show a derived precondition as such, with
the call sites that prove it, so a reader sees what carried a proof. A check
that stays because a parameter's callers do not prove its bound names, in
`--bounds` and in `NK1313`'s note, the claim that failed, the first call that
does not prove it (its line, and its file where that is another one), how many
others do not either, and what that call lacks; where the call hands on a
parameter of a private function, the calls of that one are followed to the end
of the chain (2026-12-26, #5216).

### D15 — The end of a found bound may be a linear term of one length (supervisor, 2026-11-29, #1790).

```nika
struct Sat { value: Vec[i64], lits: Vec[i64] }
impl Sat {
    fn add(mut self, l: i64) { if l >= 0 && l < 2 * self.value.len() { self.lits.push(l) } }
    fn assign(mut self, l: i64) { self.value[l / 2] = 1 }      // proved
    fn first(mut self) { if self.lits.len() > 0 { self.assign(self.lits[0]) } }
}
```

D2's end, *a length of another list*, may be a linear term of one length and
constants, `c * xs.len() + d` with `c` and `d` whole-number constants the walk
knows (`self.lits.each() < 2 * self.value.len()`), by D2's own rule: every
write to the bounded list is seen and proved within the term at that write,
and the term's list does not shrink (or, where it does, D2's second widening
holds with the term in place of the length). A read takes the bound as D1's
read does; at a call, D11 then derives `l < 2 * self.value.len()` for
`assign`, and `self.value[l / 2]` is proved under it and `0 <= l`. With
`c = 1` and `d = 0` it is D2's end as it stood.

**Why.** D1's bounds are linear terms already, D6 finds `a.len() == c *
b.len()` for a length, and D11's widening (#1673) takes `c * xs.len() + d` for
a derived precondition; leaving the field's bound at a bare length was the
one place the term stopped, and it kept `sv_sat.nika`'s
`self.value[l / 2]` checked.

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): D1's linear terms and D11's
widening applied to D2's end; only found, no written form, nobody pays who
does not ask for `--bounds`.

### D16 — A callee's found relation of a length it changes to that length before the call (supervisor, 2026-11-29, #1929).

```nika
struct Table { cells: Vec[i64] }
impl Table {
    fn grow(mut self) { self.cells.push(1) }
    fn c(mut self) -> i64 {
        let r = self.first_odd()
        if r < 0 { return 0 }
        self.grow()
        return self.cells[r]                                    // proved
    }
}
```

D12 forgets, at a call, every fact about a path in the callee's frame, and a
length the callee only grows is such a path: `r < self.cells.len()` is lost
at `self.grow()`. The same derivation as D8's finds a relation of a length in
the frame **after** the call to the same length **before** it, and to the
integer arguments: a linear inequality (`self.cells.len() >= old`, `xs.len()
== old + 1`), holding when it is proved at every return of the callee's body,
with the length at entry as `old`. At the call the walk forgets the path as
D12 says and then takes the relation as a fact, with `old` the length it knew
before the call, so a fact `r < old` gives `r < self.cells.len()` again. A
callee in a cycle takes it as D4 does: assumed, then proved at every return
under the assumption. A body that may shrink the list on some path proves no
such relation, and the fact stays forgotten, as now.

Which relations are tried is the walk's, as in D8: those its queries after
the call need. It is only found and never published (D14), and it holds for a
`mut` parameter's length as for `mut self`'s (`grow(xs)` then `xs[r]`).

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): D8's derivation, with a length
the callee changes in the place of its result, and D12's frame keeping facts
the walk throws away; only found, no written form, no meaning changed.

### D17 — A table computed from its own values has a found bound, proved by induction against the lengths that bound its positions (owner, 2026-10-09, #385).

```nika
fn distance(x: String, y: String) -> i64 {
    let mut d: Vec[Vec[i64]] = ...                    // (x.len()+1) × (y.len()+1), zeros
    for i in 1..=x.len() { d[i][0] = i }
    for j in 1..=y.len() { d[0][j] = j }
    for i in 1..=x.len() {
        for j in 1..=y.len() {
            let cost = if x[i - 1] == y[j - 1] { 0 } else { 1 }
            d[i][j] = min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + cost)
        }
    }
    return d[x.len()][y.len()]
}
```

D1 finds a bound only from writes whose values are proved within a bound that
does not read the list itself. In a dynamic-programming table (edit distance,
longest common part, about 28 sites in ADR-276 §3) every write reads other
values of the same table, so D1 finds nothing, and `d[i - 1][j] + 1` stays a
checked addition. The exact truth, `d[i][j] <= i + j`, depends on the position.

* **Rule A, found.** For a list or a list of lists that some write reads
  (`d[i][j] = … d[i - 1][j] …`), the walk tries a candidate bound: a linear
  term of the lengths that bound the writes' positions (D15's form). The
  candidates are the sum of those lengths (`x.len() + y.len()`) and each of
  them alone. It proves each candidate by induction over the writes: the
  initial values and every write that reads no value of the table are proved
  within it as D1's are, and every write that reads the table is proved within
  it while every value it reads is assumed within it. Every value the table
  holds was put there by one of those writes, so the bound holds for every
  read. A candidate that holds is the table's bound, as D1's is, and a read
  takes it, as D1's read does. The lengths' own ends are the address-space
  rule's ([ADR-367](adr-367.md)).
* **Rule B, written.** Where no candidate holds, the bound stays unfound. That
  costs only speed: the addition stays checked (§5). A program that wants it
  proved holds the table in a struct and writes the bound as that type's
  invariant ([ADR-contracts-v1](adr-contracts-v1.md)). There is no new annotation form.

A bound that depends on the position (`d[i][j] <= i + j`, segments) is not
decided here (§6). For the sites, the bound by the input lengths is enough:
the sum of two lengths does not overflow, so the `+ 1` and `+ cost` are
proved.

Decided by the owner (2026-10-09, on #385): Rule A first, Rule B as the
fallback, no annotation at the 28 sites. Recorded here by the cleanup lane on
December 7, 2026.

## 4. Considered and rejected

**Asking the author for an `assert` at the top of every private function.**
It is what ADR-contracts-v1 D4 offers today and what the owner's direction rules out:
the facts are in the callers already.

**Storing the derived claims themselves in `nikaia.derived`.** That record is
what a package's contract was derived from (ADR-251 D1); a derived
precondition is not a contract, and the proofs that matter are already kept
in `nikaia.proofs`.

**Publishing frames in the ledger for other packages.** Useful later, beside
`touches`, but it widens what a package promises; it waits for a need across
a package boundary.

## 5. Consequences

* A bound that is not found costs only speed, never a refusal
  ([ADR-prover-checks-v2](adr-prover-checks-v2.md) §5); its gap is an issue
  of the derivation, visible in the measurement (D2).
* Precision is smashing's: one interval for the whole list. A list whose
  first half is small and second half large gets the large bound.
* Part III 14.2 says that the walk takes derived preconditions and frames,
  and how `--bounds` shows them.
* Built by the issues filed under #1053 on November 7, 2026, and #1397,
  #1414, #1431, #1470, #1516, #1531, #1557 and #1688; D15 by #1790; D16 by #1929; D17 by #385.

## 6. What this does not decide

* **A type's invariant** written by the program is [ADR-contracts-v1](adr-contracts-v1.md)'s.
* **A bound written in the type** (option E of
  [ADR-prover-checks-v2](adr-prover-checks-v2.md) §3): not for element
  bounds, which are found (D2).
* **Segments** (Clousot's FunArray), for lists whose parts hold different
  ranges.
* **A bound that depends on the position** (`d[i][j] <= i + j`): D17 bounds
  such a table by its input lengths, which is enough for its sites.
