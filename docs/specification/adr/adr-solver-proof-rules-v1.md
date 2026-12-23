# ADR-solver-proof-rules-v1: Three further proof steps (a fresh definition, a substitution, polynomial steps) and the checker's size limit counted without its tests

**Status:** Accepted
**Date:** December 20, 2026 (owner's decision of the same day: move the tests
out of the checker, loosen the limit, take the new methods in; supervisor)
**Answers:** how the solver builds bounded variable addition, symmetry breaking
and algebraic reasoning on multipliers, which no chain of the existing steps
can prove, after "Solver: the open work to a solver on a par with z3 and cvc5"
(#3893)
**Supersedes / Related:** [ADR-270](adr-270.md) D5 (one small checker, under
1 500 lines; extension with arbitrary definitions rejected),
[ADR-solver-reformulation-v1](adr-solver-reformulation-v1.md) D1 (no new step
kind without its own decision) and §6

## 1. Question

Three methods of the research on changing a problem's representation close
gaps to kissat, CaDiCaL and z3 that a faster search does not close:

* **bounded variable addition** (Manthey, Heule, Biere 2012): a fresh variable
  replaces a product of literal sets and shrinks the formula;
* **symmetry breaking** (BreakID; Bogaerts, Gocht, McCreesh, Nordström 2022):
  of each class of symmetric assignments only one is searched;
* **algebraic reasoning on multipliers** (AMulet; Kaufmann, Biere 2019-2023):
  a circuit is checked as polynomials, where bit-blasting fails.

None of them is a chain of ADR-270 D5's steps: each adds clauses that do not
follow from the formula, only keep it satisfiable, or reasons in a ring that
the steps do not have. `packages/logic/src/sv_check.nika` holds 1 499 lines,
of which about 530 are tests that only live in the file.

## 2. How others do it

| tool | its step | source |
| :--- | :--- | :--- |
| DRAT-trim, cake_lpr | RAT: a clause on a fresh or blocked literal | Wetzler, Heule, Hunt 2014 |
| VeriPB | substitution redundancy and dominance with a witness | Gocht, Nordström 2021; Bogaerts et al. 2022 |
| Pacheck, PAC | linear combination, multiplication, extension in a polynomial ring | Kaufmann, Biere 2020 |

## 3. Options, weighed

* **A: external checkers** (VeriPB, Pacheck) for these proofs: fast to build,
  but the trust moves out of the checker of this package. Rejected.
* **B: no new steps**, the methods give only models and hints: they would not
  help on refuted problems, where the gap is. Rejected.
* **C: three steps of our own, each a replay, in the one checker**, with the
  limit counted on checker code only and raised. Chosen.

## 4. Decision

### D1 — The limit of ADR-270 D5 counts checker code, not tests, and is 2 500 lines.

The tests of `sv_check.nika` move to their own file of the package. The checker
for linear integer arithmetic, clauses and the steps below stays under
**2 500 lines** of code; a rule that would push it past needs a record, as
before.

### D2 — `Define`: a clause set on a fresh variable.

A step introduces a variable that occurs nowhere yet, with clauses that
contain it. It is sound because every assignment of the old variables extends
to the fresh one (RAT on the fresh literal), which is what ADR-270 D5's
rejection of arbitrary definitions asked for. The checker tests freshness and
that the clauses are satisfiable for every value of the rest, by the RAT
check on the fresh literal; it searches nothing.

### D3 — `Substitute`: a clause kept by a witness substitution.

A step adds a clause `C` with a witness `ω`, a map from literals to literals or
constants. The checker replays that the formula, with `C`'s negation added,
implies the formula under `ω` together with `C` under `ω` (substitution
redundancy, VeriPB's rule restricted to clauses), each implication a unit
propagation or a named earlier step. Symmetry-breaking clauses are written so.

### D4 — Polynomial steps over the Boolean ring.

A step adds a polynomial with integer coefficients over 0/1 variables
(`x² = x`) that is a sum or a product of earlier ones, or an extension
`v = p` with a fresh `v`. The checker replays the arithmetic exactly and
links a polynomial to a clause or a row only by a named translation step. A
multiplier is refuted or verified this way.

## 5. Consequences

* Bounded variable addition, symmetry breaking and the algebraic engine are
  built, each with its step, in this order (`Define` is smallest).
* Each step has an Alethe or VeriPB counterpart, or the export names it as
  missing; the internal checker is the authority.
* ADR-solver-reformulation-v1 §6 keeps holding for any further step kind.

## 6. What this does not decide

* A cutting-planes division of a learned pseudo-Boolean row (ADR-solver-
  reformulation-v1 §6) is not one of these and stays its own decision.
* Dominance beyond substitution (VeriPB's order-based rule) is not taken in.
