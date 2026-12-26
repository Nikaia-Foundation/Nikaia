# ADR-solver-reformulation-v1: The solver changes a problem's representation as checked steps, and picks the change per problem

**Status:** Accepted
**Date:** December 18, 2026 (owner's direction of the same day: go past the other
solvers with the newest research, especially on the transitions between kinds of
mathematics; supervisor)
**Answers:** how the solver closes its gap to z3 and cvc5 and then goes past
them, after "Solver: the open work to a solver on a par with z3 and cvc5"
(#3893)
**Supersedes / Related:** [ADR-270](adr-270.md) D5 (one proof log: combinations,
roundings, splits, extensions; every engine writes into it), D8 (the order of
the engines, each measured), D14 (the strategy layer is its own component), D28
(a non-linear term is abstracted and refined by checked lemmas), §6 (MCSAT the
candidate for complete non-linear arithmetic; an offline search for heuristics
is safe because every answer is checked)

## 1. Question

Does the solver win by a faster search in the representation it is given, or by
changing the representation (integers into a lattice, a polyhedron into a cube,
bounded integers into pseudo-Boolean or SAT, constraints into polynomials over
the reals), chosen per problem? And how does a change stay inside ADR-270 D5's
rule that no answer is trusted without its certificate?

The measurement of [`solver-research.md`](../../solver-research.md) §1 makes the
question concrete. On 578 QF_LIA files we solve 554 and z3 569, with no wrong
answer on either side. The 15 files we miss fall into two families, and each
family is the published test of one change of representation: Bromberger's
unbounded problems (the cube test) and Griggio's cut lemmas (equalities over
ℤ and Hermite cuts).

## 2. How others do it

| solver | its answer | what it costs there | source |
| :--- | :--- | :--- | :--- |
| z3 | a fixed tactic chain per logic: `solve_eqs`, `lia2card`, then an `or_else` of bit-blasting bounded problems, `pb2bv`, the bounded and the general core; in the core, Diophantine elimination, HNF cuts, the cube test | proofs only as z3's own log; a tactic's rewrite is not certified step by step | `src/tactic/smtlogics/qflia_tactic.cpp`, `src/math/lp/` (read for the survey) |
| Z3-alpha, Z3-GEX | the same tactics, the chain searched per family offline (Monte Carlo tree search, Go-Explore) | an offline search per family; z3 unchanged | IJCAI 2024; SMT-COMP 2024-2026 |
| QiuQi | the MIP view: branch on the integer variables, LP, cuts and conflict analysis in one tree | no proofs; two-page description only | SMT-COMP 2026 system description |
| cvc5 | bit-vectors as integers (int-blasting); NRA by incremental linearisation, then coverings | Alethe proofs with `lia_generic` holes | VMCAI 2022; IJCAR 2022 |
| Bitwuzla | bit-blasting with propagation-based local search in sequence | none beyond SAT proofs | CAV 2023 |

What does not transfer: none of them certifies its changes of representation;
we must (ADR-270 D5).

## 3. Options, weighed

* **A. A faster search, one representation.** Tune the simplex, the cuts and
  the branching, and leave the problem as given. The cut-lemma and
  unbounded-sage families stay out of reach: they are hard *because* of their
  representation (exponential branch-and-bound, no termination along an
  unbounded direction).
* **B. Changes of representation as uncertified preprocessing** (z3's way).
  Fast to build, but an answer would rest on an unchecked rewrite. That breaks
  ADR-270 D5, so the compiler could not drop a check on such an answer.
* **C. Changes of representation as steps of the proof log, picked per problem
  by the strategy layer.** Each change is written in D5's steps (`Combine`,
  `Round`, `Split`, `Extend`), or it only produces models and hints, which are
  checked by evaluation or need no check.

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent | if it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | the hard families never close | - | - | yes | we stay behind on QF_LIA |
| **B** | yes | yes | yes | **no**: the one proof format has holes | a wrong rewrite gives a wrong *proved*, and the compiler drops a check on it |
| **C** | yes: a probe that finds no shape costs one pass over the query | yes | yes: the compiler's tiny queries keep their fast paths (ADR-270 D12) | yes | the change is refused by the checker, and the answer falls back to the plain search |

## 4. Decision

Option C.

### D1 — A change of representation is a chain of ADR-270 D5 steps, or it gives only models and hints.

A change that a *proved* answer rests on is written into the proof log in D5's
existing steps. No new step kind exists without its own decision:

* a solved equality is a `Combine`;
* a fresh variable (Pugh's σ, `x = a + d·b`, a lattice reparametrisation
  `x = x0 + Q·λ`) is an `Extend` or a chain of them with `Combine`;
* a GCD conflict or a Hermite or Gomory cut is `Combine` and `Round`.

A change that only finds models (the cube test, the encodings into SAT, local
search, the Fourier engine of D5, any sampler) is checked by evaluating the
model, as every *refuted* answer is. Where a change cannot be written so, it is
not used for *proved*.

### D2 — The strategy layer picks the changes per problem from probes, then from a measured search.

The probes are features ADR-270 D14 reads in one pass:

* equality density;
* bounded or unbounded directions;
* 0/1 and two-value domains;
* pseudo-Boolean shape;
* coefficient size;
* non-linear terms.

They pick a pipeline of changes. A pipeline is a value, a list of named stages
with their parameters, so an offline search (Monte Carlo tree search over
pipelines, as Z3-alpha does) can tune it per family on half the SMT-LIB set
and be measured on the other half. A pipeline that a search found is a
committed table, not code. This is ADR-270 §6's offline search, taken up here
for strategies.

### D3 — The order of the changes, each measured by the families it is for.

| step | change | measured by |
| :--- | :--- | :--- |
| 1 | the unit cube test and the largest cube, before branching; Bromberger's bounded reduction where the cube test fails on an unbounded problem | the 10 `seeds/sat-unbd-sage*` files solved under 10 s; no family slower |
| 2 | equalities over ℤ during the search, not only at level zero: Hermite normal form of the asserted equalities and tight rows, the GCD test, cuts from proofs | the 6 `cut_lemma` files solved under 10 s; the 3 SMPT timeouts measured again |
| 3 | the domain view: two-value variables to 0/1, `normalize_bounds`, pseudo-Boolean rows; bounded small problems through an order or log encoding into the SAT core | the stress and SMT-LIB pseudo-Boolean shapes (a set added for it); no family slower |
| 4 | lattice reduction (LLL) of the equality kernel, branching on the reduced directions | market-split instances (a set added for it), against z3 and cvc5 |
| 5 | the strategy search of D2 over steps 1-4 | the held-out half of QF_LIA, PAR-2 against the best single pipeline |

Non-linear arithmetic follows #3899 in this order: incremental linearisation
with interval propagation through monomials; bounded bit-blasting and local
search for NIA; Handelman (Farkas-product) certificates through the exact
simplex; the real-algebraic core; cylindrical algebraic coverings with Lazard
projection. **Coverings, not MCSAT**: they sit behind ADR-270 D12's theory
interface without rewriting the SAT core. This settles §6's candidate.

### D4 — The MIP view is measured, not adopted.

QiuQi's branch on integer variables, with LP, cuts and conflict analysis in
one tree, is built as one pipeline of D2 once steps 1-2 stand. It is measured
against the CDCL(T) pipeline on the same files. The strategy keeps it where it
wins.

### D5 — Samplers: one interface for local search, the Fourier engine and any later quantum or Ising backend.

A *sampler* gets a subproblem: the atoms, a budget, and a set of at most `N`
variables, for example the neighbourhood of a conflict. It returns candidate
assignments and their scores. A candidate is only ever a hint: a phase, an
activity bump, or a start for the local search. It is never an answer before
the model is evaluated. A sampler's hints are logged, so a run replays
deterministically (ADR-270 D4). The samplers built now are the existing walk
(`sv_walk.nika`) and a Walsh-Fourier engine that relaxes each constraint to its
multilinear expansion and climbs its gradient (FastFourierSAT, AAAI 2025). An
export of the subproblem as PUBO/QUBO (monomials, with a map back to the
literals) is the plug for an annealer or a quantum backend. **No quantum method
is built now**: the survey found no speedup against Kissat or z3 on structured
instances (Brehm and Weggemans, Quantum 2026).

## 5. Consequences

* A *proved* answer never rests on an unchecked rewrite, so the solver's lead
  in certification grows with every change it adds. Alethe's `lia_generic`
  stays a hole in other solvers, and has none in ours.
* The strategy layer becomes the place where speed is decided. A pipeline
  table is data, measured per family and committed.
* New sets are added to `tests/solver/SOURCES.md` where a step needs them
  (pseudo-Boolean, market split, QF_NRA, QF_NIA).
* The compiler's own queries are not touched: ADR-270 D12's fast paths decide
  them before any probe runs.

## 6. What this does not decide

* A new step kind of the proof log (for example a cutting-planes division of a
  learned pseudo-Boolean constraint) is its own decision, when a step needs it.
* Whether a learned pipeline may differ per SMT-LIB family name, or only per
  feature vector.
* Sum-of-squares certificates through semidefinite programming. They are
  measured after Handelman's, with a floating-point SDP solver as a sampler and
  exact rounding.
* A GPU path for the Fourier engine.
