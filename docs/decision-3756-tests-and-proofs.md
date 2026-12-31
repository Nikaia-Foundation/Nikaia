# Decision basis: proving a file with its tests without proving it twice (#3756)

A study for the owner's decision. Nothing here is decided; no ADR or
specification text is written yet, and no code is changed. Figures are
**measured** (with what), an **estimate** says how it was reached.

## 1. Where the question comes from

Logic's `ledger panics` in `nikaia lower-std` doubled when 3c7ca917 added a
test to `packages/logic/src/sv_simplex.nika` that writes two fields of an
`SvSimplex` (`sx.basic = …`, `sx.big_rows = …`) and calls its methods.

The cause is not the returns rounds, as #3756 first said. It is this:

* `lower-std` proves a file with `test` blocks as it lowers it, each test a
  function (ADR-prover-loops-v1 D17). A test can write a field and call a
  private function, so D17 proves the file once, with its tests.
* The bounds walks first try to take the walk from `nikaia.proofs` alone
  (`bp_pre_walks`, `bp_walk_adopted`, ADR-270 D19 as amended on
  2026-11-30). For logic that book is written by `nikaia build` in
  `packages/logic`, which proves the file **without** its tests. The trace
  of the walk with the tests is not in it, so the walk from the book fails
  and the whole file is walked a second time, searching.
* `lower-std` does not write a dependency's book (ADR-270 D23), and a build
  keeps only the entries it asked itself. A trace that `lower-std` added
  would be dropped by the next `nikaia build` of logic.

So every file whose tests change the walk is walked twice in each cold
`lower-std`. The cache for an unchanged dependency (#3758) hides it while
logic does not change. `nikaia test` very likely pays the same in every
package; that is **not measured**.

## 2. Today's state, measured

**Logic in `lower-std`** (cold, `NIKAIA_LOWER_TIMES=1`, `target/fast`,
2026-12-14):

| Run | logic's `ledger panics` | Proved accesses in `sv_simplex.rs` |
|---|---|---|
| with the test (today) | 94 s | 3 more than below |
| without the test, with logic's book | 43 s | base |
| without the test, without a book | 88 s | base |

**A test makes the library's proof stronger, not only weaker.** With the
test, three index checks of the library are proved that are not proved
without it: `rb_has[at]` and `rb_val[at]` in `propagate_atom`, `row_at[r]` in
`gcd_unchanged`. The book is not the cause: without a book the base is the
same. The cause is not shown. The likely one is that the search for the
rules between `SvSimplex`'s list fields (ADR-contracts-v1 D21) is bounded: at most 256
facts at once (`most_held()`), with the candidates checked in batches
(`rules_batch()`). The test changes what is searched. So the walks are not
monotone in what the program contains.

**`nikaia build` and `nikaia check` prove the program without its tests.**
They remove every `test` block before anything is checked
(`crates/nikaia/src/modules.rs`, `Program::of`, ADR-testing-v1 D1). The branches for
`Item::Test` in `bounds_frame.nika` (`fields_item`) and `bounds_derived.nika`
(`derived_item_names`) are never reached there. That proof is valid for the
program without tests and for nothing else.

A probe shows what that means for a test (a struct `Pair` with two list
fields that `add` pushes together, `get(i)` reading `b[i]` after checking
`i < a.len()`, and a test that writes `p.a = [1, 2, 3]` and calls
`p.get(2)`):

* `nikaia check --bounds`: `self.b[i]  proved`, from the rule
  `Pair: length a b` and the derived precondition `get: 0 <= i, i <=
  self.b.len()`, proved at the call in `main` only.
* `nikaia test`: `index out of bounds: the len is 0 but the index is 2` at
  that line. D17 kept the check because the test breaks the rule.

With the proof without tests taken as it is, that test would read past the
end of `b` with no check. D17's reason stands.

## 3. What a test can break: the complete list

A body is proved under facts from the rest of the package. Only a fact that
is drawn from **all** of the package's code (closed-world) can be broken by
a test, because a test is more of that code. To find every such fact, every
place the walks and the prover read the whole program was read
(2026-12-14): the loops over `program.items` and over the files beside, 28
in `bounds_*.nika` and 19 in `prover_walk.nika`, and the facts the checker
hands in (`CheckFacts`). Three kinds are closed-world. Each was confirmed by
a probe: `nikaia check --bounds` removes the check, and `nikaia test` stops
the test at that line with `index out of bounds`.

| Closed-world fact | Drawn from | Broken by a test that … | Probe |
|---|---|---|---|
| A list field's bounds (ADR-prover-found-facts-v1 D2, `fields_seen`) | every write of the field | writes the field (`d.ds = [12]` where every writer puts `x % 10`) | `table[self.ds[0]]` |
| A found rule between a type's private list fields (ADR-contracts-v1 D21, `rules_candidates`) | every construction and every writing function | builds or writes the fields (`p.a = [1, 2, 3]` against `length a b`) | `self.b[i]` |
| A private function's derived precondition (D11, with the compared reads of ADR-prover-array-terms-v1 D7 and the append counts of ADR-prover-checks-v2 D13; `derived_of`) | every call of the function | calls it with less (`name_of` with a digit 12) | `table[k]` |

A write here is anything the scans count as one: an assignment, an element
written, a method that grows or empties the list, a literal or a `with`,
and a field handed `mut` to a call.

Everything else a walk reads comes from the callee alone, so a test, which no
one calls, cannot change it: what a function returns (D4), its result
summary (ADR-359 D14), what it may write (frames, D12), expression
functions, the lists a function keeps the length of (#782), `comptime`
values, ledgers. A **written** rule (ADR-contracts-v1 D18) is not on the list: D2
establishes it after every write, a test's included, where it is proved or
checked. The prover of ADR-contracts-v1 reads only written rules and callee facts.

**Privacy is the package's** (Part I: "private to its package unless it
says otherwise"), so a test in another file breaks the same facts. A probe
confirms it: a test in `other.nika` writing a field of a type in
`digits.nika`.

**What already handles tests, and where.** `lower-std` proves each file with
the other files' parses as they were read, `test` blocks included. For a
file beside, `bounds_beside` already treats a test conservatively: a field a
test writes is lost (`fields_item`), a function a test names derives nothing
(`derived_item_names`), and a field a test changes takes the rules over it
out (`changed`). So the other files' tests are covered today. A file's
**own** `test` blocks are covered for the first and the third row as well,
where the file is proved with them left in. Only the found rules do not read
a file's own tests: `rules_candidates` scans functions and methods, not
`Item::Test`.

**How sure this is.** The list comes from reading every whole-program scan,
and the probes show each row is real. A scan that does not go through
`program.items` or the files beside would be missed. None was found, but
that is not a proof. Before any option ships, a test per row and per place
(the same file, another file) should show the check kept.

**Records for re-proving only where needed** (option 3's full form). Each
row was checked for whether a walk records every read of it (2026-12-14):

| Fact | Where a walk reads it | Recorded |
|---|---|---|
| A field's bounds | only through `bounding_assumed`; the other reads of `walk.assumed` are of the body's own names, and the direct reads of `context.around.field_bounds` are the walks over fields and `rules_check`, which keys its cache by them | completely: `assumed_read` |
| A found rule | given at the walk's start (`rules_settle`) for `self` and each parameter of the type, and used from `walk.rules` | completely, and more than used: `used` names every rule given (`rules_used`) |
| A derived precondition | only a function's **own** entry, at its start (`bounding_derived_entry`, "the one part of `context.around.derived` a walk reads"); a caller reads of its callee the claims to prove and the appends it counts, both read off the callee's source by `derived_of`, never its entry | implicitly: by the body itself (`derived_key`); what each call proved, by `BoundsProven.derived` |
| What a function returns (D4, D5) | at each call | completely: `found_read`, `found_asked`, `self_read` |

So the records are complete for the three rows and for what follows from
them, as far as reading shows. Two things are still missing:

* **The records leave the walk only for `rules_check`.** `assumed_read`,
  `found_read` and `self_read` key that cache and are not handed back with
  `BoundsProven`. Handing them back changes nothing else.
* **Nothing can shrink.** Derived preconditions, the held rules and the
  walks over fields and returns only **grow** across rounds
  (`derived_settle`, `bp_rules_again`, `bp_pre_walks`). Re-proving after a
  test broke a fact needs them to **shrink**. The order of the rounds makes
  the dependencies one-way: the walks over fields and returns run before any
  derived precondition is set (`bp_pre_walks` comes before the main loop),
  so a broken precondition never reaches them. A broken field bound or rule
  does: both walks read them.

`Item::Bench` has branches in the scans but no syntax: the parser makes
none, so a bench cannot break anything today.

## 4. Options

### 0. Do nothing

D17 stays. A file whose tests change the walk is proved with its tests,
twice where the book lacks the trace.

* For: sound; no work; the cache of #3758 hides it while the dependency is
  unchanged.
* Against: every cold `lower-std` pays it (94 s instead of about 43 s for
  logic, **measured**), and probably every `nikaia test` too (**not
  measured**). A test can change the library's proof either way (§2).

### 1. `nikaia build` also proves each file with tests as the tests see it

The package's own build writes the traces that `lower-std` and
`nikaia test` ask for.

* For: one rule ("a package writes the book of its own questions") is kept;
  `lower-std` and `nikaia test` then take both walks from the book.
* Against: every `nikaia build` of a package with tests proves those files
  twice (**estimate** from §2: up to about twice the proving time of such a
  file on a cold book). The second proof is still a full one, and a test still
  changes the library's code.

### 2. One proof that already gives up what the tests touch

`nikaia build` keeps the `test` blocks in the program it proves, without
compiling them. Every fact a test could break is dropped up front: a field a
test writes gets no bounds and no rule, and a private function a test calls
derives nothing. The `Item::Test` branches of §2 already do the first and
the third; the rules (ADR-contracts-v1 D21) would need the same. Then one proof is
valid with and without the tests, and D17's second proof is gone.

* For: simple, and mostly built: `bounds_beside` already does this for the
  other files' tests, and `fields_item` and `derived_item_names` for a
  file's own (§3); what is missing is the found rules reading a file's own
  tests, and proving a file with its `test` blocks left in rather than
  removed or turned into functions. One proof for the build, `lower-std`
  and `nikaia test`; a test can no longer change the library's code.
* Against: the program loses proofs wherever its tests touch private
  state, even when they keep every rule. **Measured** (§6): one index of
  logic against today's `nikaia build`, four overflow checks of logic
  against today's `lower-std`, none of the compiler. The `test` blocks must
  be left out where the program is emitted (`nikaia build` keeps them out
  today by removing them before anything is checked).

### 3. Reuse the proof without tests; re-prove only where a test breaks a fact (the owner's proposal)

1. Take the proof without tests (from the book, cheap).
2. Walk the test bodies under its facts, as callers and writers: does each
   write keep the field's bounds and the type's rules, and does each call
   prove the callee's derived precondition? These are proof questions at the
   test, never checks in it: the test runs as written.
3. Where a test breaks a fact, re-prove only the library bodies that read
   it (§3), and from them what depends on them, until nothing changes. The
   library keeps its checks exactly there.

A first step needs no records at all: where no test breaks a fact, the proof
without tests is taken whole; where one does, the file is proved with its
tests as today.

* For: the library's code is the code `nikaia build` proves unless a test
  breaks a fact it uses; `nikaia build` costs nothing more; the questions at
  the tests are few. **Estimate** for logic in `lower-std`: about 43 s plus
  the tests' questions, if the test of 3c7ca917 breaks no fact; whether it
  does is not measured.
* Against: the most work; the full form needs the records of §3 completed
  and shown complete, and derived preconditions and the walks over fields
  and returns that can shrink. A file's result is no longer what a single
  proof with its tests finds: here it is three proofs fewer (§2). That is
  sound, but a reviewer must accept it.

Rejected beforehand: a check at the test site (the test stops where it
breaks a fact). It would stop a correct test that probes a function over a
range the program never uses, and hide a real fault there (owner,
2026-12-14).

## 5. How others do it

* **Rust** compiles tests in a separate `cfg(test)` build of the crate. The
  optimiser runs again on that build and shares nothing with the normal
  one. It derives no facts from the whole crate that a test could break,
  because bounds checks are removed locally by LLVM, not from the crate's
  callers.
* **Dafny, Why3, SPARK** prove each function against stated contracts. A
  test is one more caller that must meet the precondition. Nothing is
  derived from the set of callers, so a test cannot weaken another
  function's proof. Nikaia's derived facts are closed-world (D2, D11,
  ADR-contracts-v1 D21), which these tools avoid.
* **rustc's incremental query system and Salsa** recompute only the queries
  whose recorded inputs changed (red-green marking). Option 3's full form is
  that idea applied to the bounds walks. It is as sound as its records of
  what each query read are complete.

## 6. Measurements (2026-12-14)

All counted with `target/fast` built from `develop`. The prototypes behind
them (a switch that keeps the `test` blocks in `nikaia check`, one that
turns them into functions there and in `lower-std --bounds`, and the found
rules dropping a field a file's own test changes) were not committed.

**1. `nikaia test` pays the second walk too.** `nikaia test` in
`packages/logic` proved seven walks afresh and rewrote `nikaia.proofs`: 66
entries and seven traces of `nikaia build` removed, 59 entries and seven
traces of the walk with the tests added. `nikaia build` and `nikaia test`
therefore overwrite each other's book, and each pays the search after the
other ran.

**2. What option 2 costs.** The `--bounds` reports, compared on the entries
both list (a test body's own checks are left out):

| Package | Against | Entries | Proved before | Proved with option 2 | Lost | Won |
|---|---|---|---|---|---|---|
| logic | `nikaia build` today (tests removed) | 2290 | 1209 | 1213 | 1 (`sv_num.nika:182`) | 5 (`sv_simplex.nika`, §2) |
| logic | D17 (tests as functions) | 2290 | 1193 | 1213 | 4 (`n + 1` in `sv_elim.nika`, `sv_smt.nika`) | 24 (`sv_sat.nika`) |
| compiler | D17 (tests as functions) | 8263 | 6203 | 6203 | 0 | 0 |

The 24 that D17 loses in `sv_sat.nika` are D17 being cautious, not option 2
missing a fact. With the tests as functions, a test hands an `SvSat` to the
helper `sv_sat_test_run(…, mut s: SvSat, …)`. The found rules count that as
a change outside the type's methods and drop all 19 of `SvSat`'s fields. The
helper changes `s` only through `solve`, a method that keeps every rule. A
helper that wrote a field itself is read as a writer in every one of these
proofs, because its body is a function's.

Dropping the found rules over a field a file's own test changes cost nothing
measurable: the compiler's report is the same with and without it.

**Probes for option 2**, each with `nikaia check --bounds`: tests removed,
tests left in, and tests as functions. A field's bounds (`d.ds = [12]` in a
test), a found rule and a derived precondition (`p.a = [1, 2, 3]` and
`p.get(2)`), each with the test in the same file and in another file of the
package. With the tests left in, every check stays, as with the tests as
functions. With them removed, every one is proved away.

**3. The test of 3c7ca917 breaks no fact.** `SvSimplex` has 32 found rules
and none names `basic` or `big_rows`; no rule is looked for over `big_rows`
at all. Every read that uses a value of `basic` or of `big_rows[].cols` as an
index is checked, or proved from a check just before it or from a loop's
bound. The one derived precondition of a function the test calls,
`big_entering: 0 <= r`, holds at the test's call `big_entering(0, …)`.

**Found on the way** (not part of the question):

* The test "… x + y - 2z = 1 is refuted by the GCD test, branching alone
  runs out of cases" (`packages/logic/src/sv_simplex.nika:4055`) overflows
  its stack under `nikaia test` in `packages/logic`; the other 60 pass.
* The same test body that type-checks in `main.nika` is refused with NK1102
  when it stands in a second file of the package (a list of text literals
  handed to a `ref Vec[String]` parameter). It was not reduced further.

## 7. Recommendation

**Option 2.** It costs one proved index of logic against today's
`nikaia build`, four overflow checks against today's `lower-std`, and none
of the compiler (§6). It needs no records, no fallback and no shrinking. A
test can no longer change the library's code, and `nikaia build`,
`nikaia test` and `lower-std` prove the same program, so they share one
book and none of them walks twice. For logic's `ledger panics` in
`lower-std` that is about the 43 s of the run without the test (an
**estimate**: that run took every walk from the book, as each would then).

What it takes:

1. The found rules drop a field a file's own `test` block changes, as they
   already do for another file's (`bounds_rules.nika`, Nikaia).
2. `nikaia build`, `check` and `test` prove the program with its `test`
   blocks left in, not compiled, and leave them out where the program is
   emitted (`crates/nikaia/src/modules.rs` removes them today; Rust).
3. `lower-std` and `nikaia test` prove each file with its `test` blocks left
   in, which is how `lower-std` already reads it, and lower the parse with
   the tests as functions from that proof (ADR-prover-loops-v1 D16). The
   library's nodes have the same ids in both parses (D17 relies on it), so
   the proof applies; a test function has no proof and keeps every check
   (`crates/nikaia/src/contracts/panics.rs`, `bounds.rs`; Rust).
4. D17 is replaced: a file is proved once, its tests left in and read
   conservatively, for every command.

Steps 2 and 3 change existing Rust, which the rule on new features
(CLAUDE.md, *Written in Nikaia only*) leaves to the owner's word.

Option 3 is not needed now. What it adds over option 2, the proofs a test
that keeps every fact would leave standing, is at most a handful (§6), and
it costs records, shrinking and a fallback.

The risk, named: option 2 is as sound as its conservative reading of the
tests. §3 lists what a test can break, and a probe confirms each row in the
same file and in another; a fact §3 missed would be missed here too.
Before it ships, those probes become tests in `tests/compiler/tests/`.

## 8. Built (2026-12-14)

Option 2 is built as ADR-prover-loops-v1 D18, which replaces D17:

* The found rules drop a field a file's own `test` block changes
  (`bounds_tests_changed`, step 1).
* `nikaia build` and `check` set the `test` blocks aside
  (`Program.set_aside`): neither checked nor emitted, read by the walks
  (step 2).
* `lower-std` proves a file with tests as the package proves it and hands
  that proof to the lowering of the parse with the tests as functions
  (`bounds::hand_over`); the counters a walk found never negative are kept by
  where the body stands, not by its address (step 3 for `lower-std`).
* Tests: `a_test_that_breaks_a_found_rule_keeps_its_check`,
  `a_test_that_writes_a_list_field_keeps_its_bound`,
  `a_function_a_test_calls_derives_no_precondition`, each proved without
  its test block and checked with it.

**Measured** (cold `lower-std`, `NIKAIA_LOWER_TIMES=1`, `target/fast`, one
machine, 4 cores): logic's `ledger panics` 143 s with the build's old book,
46 s once `nikaia build` in `packages/logic` wrote the book with the tests set
aside. The lowered library is the same in both runs. Against D17 the lowered
library proves 25 accesses more in `sv_sat`, 5 fewer in `sv_simplex`, 2 fewer
each in `sv_elim`, `sv_smt` and the runtime's `text_float`; every test function
keeps all its checks.
