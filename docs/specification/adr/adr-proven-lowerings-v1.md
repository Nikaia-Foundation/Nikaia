# ADR-proven-lowerings-v1: The Lowerings That Remove a Check Are a Table - Each Entry's Proof Obligation Generated, Discharged or Listed

**Status:** Accepted
**Date:** December 20, 2026
**Answers:** whether the lowering rules that remove a run-time check are
written as data rather than decided inline where each is emitted (owner,
2026-12-20: they are data);
built as [#4362](https://github.com/Nikaia-Foundation/Nikaia/issues/4362)
**Related:** [ADR-prover-checks-v2](adr-prover-checks-v2.md) D2 (no level
removes a check that is not proved), D4, D10 and D13 (what a removed check
lowers to: `proven::read`, `write`, `add`, `sub`, `mul`, `push`, `extend`);
[ADR-270](adr-270.md) D5 (a check is removed only on a certificate its checker
accepts) and D30 (the checker proved sound by the language's own prover; what
it cannot yet prove is the language's work list);
`docs/formal-semantics.md` (owner, 2026-11-30,
[#3006](https://github.com/Nikaia-Foundation/Nikaia/issues/3006): a rule is
provable in three pieces, what Nikaia means, what the emitted code means and
the lowering rule as a relation between them, and its obligation is one closed
formula per rule, not per program)

## 1. Question

ADR-270 D5 removes a check only on a certificate: the prover shows, for this
program, that the side condition holds at the site (`i` is inside `xs`, the
product fits its type). That proves the *premise*. It does not prove that the
*rule* is right: that writing `proven::mul(a, b)` where the side condition
holds means what Part I says `a * b` means. Today that second step is trusted.

`docs/formal-semantics.md` says how to stop trusting it: one closed formula per
rule, proved once. That cannot be acted on while the rules are arms of a
match. Every removed check is emitted as a call into `nikaia_std::proven::*`,
and each of the 41 sites that write one (18 operations, December 2026) decides
inline, in its own arm, whether the proven or the checked form is written.
Nothing names the set, so nothing can count it, generate its obligations or
ask whether a member is proved.

## 2. How others do it

* **CompCert** proves each pass of the compiler correct in Coq, for every
  program. The passes are code, and the proof follows the code's structure.
  That is the "for every program" case `docs/formal-semantics.md` calls the
  research question; it is not what this record decides.
* **Alive** (LLVM) writes peephole optimisations as a table of rewrites, each
  with a precondition, and generates one SMT query per entry that shows the
  rewrite refines the source. A rewrite that does not verify is not merged.
  That is the shape decided here: a local rule with a side condition, stated
  as data and checked by a generated formula.
* **CakeML** and **seL4** check their output per build (translation
  validation), which `docs/formal-semantics.md` names as the step between; a
  table does not exclude it.

## 3. Decision

### D1 - Every lowering that removes a check is an entry of one table.

An entry has four fields: the Nikaia construct it matches, the form of the
emitted Rust (the `proven::` operation and its arguments), the side condition
whose certificate licenses it, and the Part I section that says what the
construct means. The table is Nikaia data in the compiler's source, not a
comment and not a file beside it. It holds exactly the operations
`nikaia_std::proven` offers: an operation in `proven` without an entry, or an
entry without the operation, is an error of the build.

### D2 - The emitters take their form from the table and decide nothing inline.

A site that may write a proven form asks the table for its entry and writes
what the entry says when the certificate of the entry's side condition is
there, the checked form otherwise. Moving the sites onto the table changes no
emitted program: the output of `lower-std` before and after is byte-identical,
and that is the whole test of the move.

### D3 - An entry's proof obligation is generated from the entry, never written.

From the entry and the meaning functions of `docs/formal-semantics.md` the
compiler writes the closed formula: for all inputs where the side condition
holds, the Nikaia meaning equals the meaning of the emitted Rust. The prover
proves it, its certificate is kept in `nikaia.proofs` and replayed like every
other. A hand-written formula per entry would drift from the entry and is not
allowed.

*As built (#4362).* `nikaia run scripts/lowerings.nika -- --refresh` writes the
formulas into `packages/semantics/src/lowerings.nika`, one function per entry
and number type; `--check` refuses a file that is not the one the table gives
and a claim that is not proved. The formula speaks of the exact number the
construct comes to, not of its two operands: where the entry's condition holds
for that number, it lies inside the type, and the emitted Rust number
(`rust_i32` and its kin in `rust_numbers.nika`) equals it. It therefore holds
for every pair of operands and needs no products of two unknowns. Two things it
does not show:

* That `means_mul` stops exactly where the number lies outside the type. The
  tool asks that the meaning function is there; that its `checked_mul` is null
  exactly outside the type is the definition of `checked_mul`, not a claim.
* Anything at `i64` and `u64`: a number outside them fits no type the model
  could be written in. They stand on the D4 list.

These claims are plain enough that the prover decides them anew at every check
and writes no certificate for them; one that needs a search is kept in the
package's `nikaia.proofs`.

### D4 - An entry without a discharged obligation is on a named list.

Each entry carries a replayed certificate or a line on the list of the
lowering's axioms, with the reason (no meaning function yet; a theory the
prover lacks, such as products of two unknowns). The list is written beside
the build and shrinks as obligations are discharged; a lane fails when an
entry has neither. This keeps ADR-270 D30's rule one layer out: what the
prover cannot yet prove about the compiler is the language's work list,
visible and counted.

*As built (#4362).* The list is
`crates/nikaia-compiler/src/proven_lowerings.axioms`, one line
`CALL TYPE REASON` each, `*` for an operation without a meaning function. The
same `--check` fails on an entry with neither a proved formula nor a line, on a
line without a reason, and on a line whose entry is proved or gone.

## 4. Consequences

* The trusted part of a removed check shrinks from "every emitter arm that
  writes a `proven::` call" to the entries on the D4 list, each named.
* A new removed check is added as an entry, and the D1 error stops one being
  added past the table.
* The first entry proved is `mul`, the rule `docs/formal-semantics.md` works
  through, at `i32`, `u8` and `u32`, with `add` beside it (D3, *As built*).
* The other entries need meaning functions in the form #3006 sets out before
  their obligations can be generated.

## 5. What this does not decide

* The rest of the lowering (control flow, `match`, calls, ownership). Their
  obligation reads "for every program" and needs induction over program
  structure; a table makes them no more provable.
* A proof assistant in the repository; `docs/formal-semantics.md` leaves that
  open until #3006 reports.
* Translation validation per build; it stays open beside this.
