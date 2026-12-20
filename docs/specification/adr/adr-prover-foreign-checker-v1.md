# ADR-prover-foreign-checker-v1: A second checker for the proof log is written in Lean 4 and proved there, outside this repository, and replays the certificate the compiler acted on

**Status:** Accepted
**Date:** December 20, 2026
**Answers:** in which foreign system an independent checker for the solver's
certificates is written and proved, so that a dropped check rests on a
certificate a tool outside this repository has replayed (#4289)
**Supersedes / Related:** [ADR-270](adr-270.md) D5 (one proof format, replayed
by a small checker without search; the compiler drops a check only on a
certificate it has checked), D6 (the Alethe export, so that a checker this
layer does not trust can check what the reference solver claims), D30 (the
checker's soundness claims proved in Nikaia);
[ADR-solver-xor-v1](adr-solver-xor-v1.md) D2 and D5 (the four XOR steps, which
the prover's path does not reach)

## 1. Question

Is a second checker for the proof log written and proved in Lean 4, in
Isabelle/HOL, or in CakeML — or not written at all?

Without an answer the trust chain has no link from outside. `docs/formal-verification.md`
lists, for *the kernel itself*, "a second, independent checker, or one proof of
it in an outside system" as **open**. ADR-270 D5 makes the small checker the
one thing the compiler trusts when it drops a check, and nothing has ever
replayed its verdicts. ADR-270 D30 proves the checker's soundness claims with
the prover whose trust rests on that checker, which finds defects but does not
reach outside. ADR-270 D6's Alethe export re-derives a refutation rather than
replaying a certificate, and so answers a neighbouring question, not this one.

It cannot default: the artefact is neither `.nika` nor a `tools/*.nika` helper,
so CLAUDE.md's *Written in Nikaia only* does not cover it, and the choice fixes
what the trusted base contains.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Lean 4 (`bv_decide`) | A checker function proved in Lean; `verifyCert cnf cert = true` implies `cnf` unsatisfiable | `native_decide` justifies the run through an auxiliary axiom and trusts Lean's native evaluation | [LeanSAT](https://reservoir.lean-lang.org/@leanprover/LeanSAT); [arXiv:2611.37210](https://arxiv.org/abs/2611.37210) |
| Lean 4 (PBLean) | Reflection: a boolean `check(F, π)` replays every step, soundness proved in Lean without custom axioms | Explicit proof terms exhaust memory at tens of thousands of steps, so the axiom is taken | [arXiv:2602.08692](https://arxiv.org/abs/2602.08692) |
| Isabelle/HOL (AFP *Simplex*, *Farkas*) | The Dutertre-de Moura solver verified, Farkas' lemma proved on top, minimal unsatisfiable cores | The code generator is trusted, and the reader of the proof file sits outside the generated core | [AFP Farkas](https://isa-afp.org/entries/Farkas.html) |
| Isabelle/HOL (CeTA, mixed integer) | Branch-and-bound for linear mixed integer arithmetic, soundness proved, code-generated | As above | [CeTA LIA](https://isafor-ceta.uibk.ac.at/experiments/lia/paper.pdf) |
| CakeML (CakePB, cake_lpr) | Cutting planes, RUP and strengthening checked; verified in HOL4, compiled by CakeML, the reader verified too | Pseudo-Boolean means 0-1 variables only | [CakePB](https://gitlab.com/MIAOresearch/software/cakepb) |
| Dafny, SPARK | No certificate; the solver's word is taken | A solver defect is a wrong verdict | ADR-270 D5 |

What does not transfer: CakePB's reach. Pseudo-Boolean constraints are linear
inequalities over 0-1 variables, while `Farkas` and `BigFarkas` carry `i64` and
`bigint` coefficients over the integers; bit-blasting those is not an option at
64 bits. CakePB fits a clause and PB layer, not unbounded integer arithmetic.
ADR-solver-xor-v1 §2 already rules VeriPB out as "a checker beyond clauses" —
that reason falls away when the checker is not ours to read and keep small, but
the encoding mismatch stays.

Not verified: whether Lean's Farkas development covers the certificate shape
`Farkas` uses directly, or only the theorem of alternatives. The first build
item settles it.

## 3. Options, weighed

The proof log has fourteen step kinds (`SvStep`, `sv_proof.nika`), every one of
them dispatched by `sv_check.nika`. The prover's path reaches ten: the four XOR
kinds are reached from `sv_sat`, `sv_smt`, `sv_cnf` and `sv_dimacs`, that is
from DIMACS and SMT-LIB input, and `logic_lia.nika` names none of them. Of the
ten, three are clausal (`Input`, `Learn`, `Delete`) and seven arithmetic.

### Option A — Lean 4

The artefact is a Lean development: a `check` function over our step kinds, a
soundness theorem per kind, and a reader for `nikaia.proofs`. It is run on the
proof books in CI and yields a Lean theorem per book, not only a verdict.

### Option B — Isabelle/HOL

The same, against the AFP's *Simplex*, *Farkas* and the mixed-integer
branch-and-bound, code-generated into an executable that reads `nikaia.proofs`.

### Option C — CakeML

Our arithmetic steps are encoded into VeriPB's kernel format and handed to
CakePB. Only the clausal and PB-shaped part arrives; the integer steps do not.

### Option D — Nothing beyond D30

ADR-270 D30 alone: the checker's soundness claims proved in Nikaia.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | only the stronger claim pays: the checker runs in CI, never in a build | the certificates are machine-made; nobody writes a proof for this | an ordinary `nikaia check` is untouched | ADR-270 D5's rule — replay without search — applied to the checker itself | a wrong mapping of a step kind gives a false pass; CI disagreement with `sv_check` is what shows it |
| **B** | same | same | same | same | same, and the generator and reader are trusted besides |
| **C** | same | same | same | breaks D5's one-format rule: a second encoding, for a part only | the encoding hides a step the format allows |
| **D** | nothing outside pays, and nothing outside checks | same | same | leaves the open row of `docs/formal-verification.md` open | the circle stays unnoticed |

A and B are close. No number decided between them; Isabelle's integer
arithmetic is further along, and that pulled against A. What decided was D4
together with the reader: the reflection pattern of PBLean is the shape of our
problem, three of the ten kinds come almost free from `bv_decide`, and AnTT's
libraries follow Lean and Mathlib, so a Lean development is legible to the
outside readers who matter most without a translation step.

## 4. Decision

### D1 — The second checker is written in Lean 4 and proved there.

It is not written in Nikaia: a checker that shares this repository's reading of
its own format answers nothing. Isabelle/HOL lost on the reader and on D4, not
on reach; it is the fallback if D4 below cannot be met. CakeML lost on the
encoding mismatch of §2. Doing nothing lost because it leaves the row open.

### D2 — It replays the certificate, and derives nothing.

For a book entry it reads the steps `sv_check` accepted and recomputes each
one. It never searches, never calls a solver, and never re-derives a refutation
of its own: that is ADR-270 D6's Alethe lane, and a different claim.

### D3 — Ten step kinds, in two groups.

The clausal kinds (`Input`, `Learn`, `Delete`) are mapped onto Lean's verified
LRAT checking. The arithmetic kinds (`Farkas`, `BigFarkas`, `Combine`, `Round`,
`ClauseBound`, `Split`, `Extend`) get a soundness lemma each. The four XOR
kinds are out of scope while the prover's path does not reach them; a decision
that brings an XOR step onto that path brings them in with it.

### D4 — What is trusted is named with every claim.

The checker's verdict is reported as "replayed by a checker proved in Lean 4,
executed under `native_decide`". The axiom behind `native_decide`, the reader
of `nikaia.proofs`, and the facts `prove.rs` collects are each outside the
proof and are named wherever the result is stated. The phrase "the chain is
closed" is not used; "one layer deeper than today" is.

### D5 — Disagreement is a defect of this repository until shown otherwise.

Where the Lean checker refuses a book entry `sv_check` accepted, the entry, its
query hash and both verdicts are filed as a bug, and the dropped checks resting
on that entry are treated as unproved until it is settled.

## 5. Consequences

A dropped check can, for the first time, be named together with a tool outside
this repository that replayed its certificate — for the clausal kinds through
Lean's verified LRAT checking, for the arithmetic kinds through lemmas proved
in Lean. The open row of `docs/formal-verification.md` for *the kernel itself*
is answered for those kinds and stays open for the rest.

The cost this accepts: a development in a language nobody on this project
writes today, kept in step with `SvStep` by hand. Every new step kind now costs
a soundness lemma in Lean besides its rule in `logic_lia.nika`, and ADR-270
D13's "one rule per theory" gains a second half. A step kind added without it
leaves a hole that no CI run reports, so D3's list is the record of what is
covered.

`Round` and `Extend` have no counterpart found in Lean or in Isabelle: the
published Farkas developments are over ordered fields, that is the rationals,
and the integer part is ours in either world. Two of the ten kinds are new
work, not a mapping.

## 6. What this does not decide

* Where the Lean development lives (this repository, beside it, or its own) and
  who maintains it: #4289's build items.
* Whether the reader of `nikaia.proofs` is itself proved. CakeML's answer is
  yes and is the reason that ecosystem exists; Lean's is no. Asked again if the
  reader ever becomes the weakest link.
* Whether the facts `prove.rs` collects describe the program. ADR-270 D5 does
  not decide it either; the Kani lane (#4284) narrows it.
* Whether ADR-270 D6's Alethe lane is kept once this checker runs. Both answer
  different questions today, and dropping one is its own decision.
