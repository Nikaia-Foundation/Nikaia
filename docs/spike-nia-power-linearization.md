# Spike: power lemmas for the non-linear loop (incremental linearization)

**Date:** December 16, 2026
**Status:** a spike, measured; not on `develop`. Branch
`claude/zen-davinci-5vlih5`.
**Question:** does the axiom set of *Revisiting Incremental Linearization for
Nonlinear Integer Arithmetic* (Dančo, Chvalovský, Janota, arXiv 2608.04835,
August 2026) make our non-linear loop ("Solver: non-linear terms by
abstraction, exact model evaluation and checked refinement lemmas (ADR-270
D28)", #1339) solve more QF_NIA files?
**Related:** [ADR-270](specification/adr/adr-270.md) D28 (the loop),
[`solver-workload.md`](solver-workload.md) (what the compiler asks),
`packages/logic/src/sv_nl.nika`, `packages/logic/src/sv_lemma.nika`

**The answer, first:** the power lemmas alone are not a gain: 5 of 285 files
instead of 3 (z3: 55, cvc5: 31). They are sound and they do what they should
on the files where the loop gets far enough, two of them solved where z3 runs
out of time. What stops the loop is not the lemmas but the loop: it solves
the whole abstraction again in every round, so a round costs more with every
lemma, and the linear model walks away along a direction no local lemma cuts.
The paper's axioms pay off only on a loop that solves incrementally and
repairs models; that is the work to do first.

---

## 1. What the paper changes

The paper keeps incremental linearization (each non-linear term a fresh
variable, a linear model checked against the exact semantics, violated lemmas
added) and changes three things:

1. **Powers are terms of their own.** `x^k` gets secant bounds through the
   origin and `(v, v^k)` (`v` the model's value of `x`), sign and exact-value
   lemmas, and gap lemmas that leave no integer room between two consecutive
   powers. Earlier axiom sets, ours too, see `x*x*x` only as two binary
   products.
2. **Mixed monomials `x^k·y^l`** get bounds by the signs of `v^k` and `w^l`.
3. **Refinement is selective** (only the terms an implicant of the model
   needs), and a **model repair** fixes the variables the failing terms do not
   read and runs restricted linear searches.

Its strongest result is the family `20220315-MathProblems` (1 100 files of
sums of cubes, magic squares of powers): 585 solved against z3's 118, at a
180 s limit, on top of z3's linear solver.

## 2. What the spike built

In `packages/logic`, behind parameters of `sv_params` that default to today's
behaviour (`new:` engine settings):

* `nl_rounds` (default 24, the old constant `sv_nl_rounds()`).
* `nl_powers` (default `false`): a product term whose factors are all powers
  of one integer variable is read as `x^k` (`sv_nl_power`), and gets, before
  the product schemas, four schemas at the model's value `v`:
  `pow-sign`, `pow-gap` (the integer secant through `v` and `v + 1`),
  `pow-origin` (the paper's secant through the origin, inner and outer side)
  and `pow-point`. Each is derived by the checker from the schema and `v`,
  as every D28 lemma is.
* `nl_power_all` (default `true` when `nl_powers` is on): every violated power
  lemma of a term is added in a round, not only the first.

Not built: mixed monomials, selective refinement, the paper's repair search,
an Alethe rule for the power schemas (they fall to `lia_generic` in
`sv_lemma_alethe`), real variables (the schemas are integer-only; the loop
does not offer them where the query has reals).

A test (`the power schemas hold at every integer and are violated off the
power`, `sv_lemma.nika`) checks every schema for `k = 2..5`, `v = -6..6` at
every integer `x = -9..9` against the exact power, and that the schemas cut a
model off by one from the power.

## 3. The measurement

**Set** (285 files, `QF_NIA`, all from SMT-LIB's submission repositories):
`20220315-MathProblems` from `SMT-LIB/benchmark-submission-2022` at
`81a39628`, every file but `STC_*` plus every tenth `STC_*` file (200 files);
`20230321-UltimateAutomizerSvcomp2023` (58, program verification, no status)
and `20230328-sqrtmodinv-hoenicke` (27) from
`SMT-LIB/benchmark-submission-2023` at `7f993a01`.

**Run:** 10 s wall clock per file and solver, 4 vCPU shared machine, three
files at a time; ours is the rod binary (`scripts/solver.nika build`) called
per file with the engine settings; z3 4.15.4 (the paper's version) and cvc5
1.3.1 (release binaries). No answer of any solver contradicts a file's
status; ours' models and certificates are checked by the rod.

| solved (10 s) | math (200) | ua (58) | sqrtmodinv (27) | all (285) |
| :--- | ---: | ---: | ---: | ---: |
| ours, today (`new`) | 3 | 2 | 0 | 5 |
| ours, `nl_rounds=1000` | 4 | 2 | 0 | 6 |
| ours, `nl_powers=true` | 5 | 2 | 0 | 7 |
| ours, `nl_powers=true,nl_rounds=1000` | 5 | 2 | 0 | 7 |
| z3 4.15.4 | 19 | 19 | 17 | 55 |
| cvc5 1.3.1 | 14 | 15 | 2 | 31 |

With the power lemmas ours solves `STC_0151` and `STC_0701` (`x³+y³+z³ = k`),
which z3 and cvc5 do not within 10 s, and `STC_0511`, which cvc5 does not.
That is the paper's effect, in miniature.

**Why ours stops** (today's settings, 285 files): 218 `unknown (non-linear,
budget)`, 52 `unknown (cases)`, 9 `unknown (overflow)` (all in
`sqrtmodinv`: 2^128-sized constants, ADR-270 D11).

## 4. What limits the loop

1. **Every round solves from scratch.** `sv_nl_engine` builds the facts plus
   all lemmas so far and calls `sv_smt_engine_set` anew. On
   `STC_0011.smt2` (`x³+y³+z³ = 11`) with the power lemmas, the work is
   3 784 after 24 rounds, 14 027 after 50, 58 418 after 100 and 270 689 after
   200: a round costs in proportion to the lemmas before it, the whole run
   grows with the square of the rounds. At the build-time case budget the
   engine gives up around round 100 (and that is reported as `non-linear,
   budget`); with `cases=1000000` 400 rounds pass 30 s.
2. **The model walks.** A trace of the same file: the linear models are
   `(1, -1, -1)`, `(0, -2, 1)`, `(1, 0, 10)`, ... then `(1, -k, k)` for
   `k = 3, 4, ... 39` by round 400. Each lemma cuts the model at its point;
   the line `y = -z` stays open just beyond it, so the next model takes one
   step further out. The solution `(3, -2, -2)` is near the start. The paper
   meets this with its repair (fix the variables a failing term does not
   read, search the rest linearly) and with the frontier choice of tangent
   points; a lemma set alone does not.
3. **The 24-round cap** answers most files in milliseconds; raising it alone
   gains one file (`STC_0521`) and turns 113 quick answers into timeouts.

For the compiler none of this matters today: its queries are linear, one to
four variables (`solver-workload.md`). The gain would be in the goal of
ADR-270 to be measured against SMT-LIB, and in program verification queries
of the `ua` kind (`cohencu.c`: cubes computed in a loop).

## 5. Recommendation

1. **Make the loop incremental** before more lemmas: keep the engine's state
   across rounds and add each round's lemmas as clauses (the SAT core's
   learned clauses and the simplex's basis survive). Measure it on the same
   set; it is the precondition for every refinement scheme, the paper's or
   D28's.
2. **Then a model repair of the paper's kind**: on a broken model, fix the
   variables the broken terms do not read and solve the rest; a search that
   succeeds answers `sat` with a model the checker evaluates as any other.
3. **Then the power schemas of this spike**, measured again; they are sound
   and checked, cheap to keep, and need an Alethe justification before they
   leave the spike (`la_generic` with the secant's coefficients is the likely
   one; open).
4. Mixed monomials and selective refinement after that, by measurement.

Each step needs its own issue; whether the solver should invest in QF_NIA at
all, given what the compiler asks, is a priority question, not one this
spike decides.

## 6. Reproducing it

```
git clone --filter=blob:none --no-checkout https://github.com/SMT-LIB/benchmark-submission-2022
# sparse-checkout non-incremental/QF_NIA/*, same for -2023; copy as in §3
nikaia run scripts/solver.nika -- build       # prints the rod binary
ROD new:nl_powers=true,nl_rounds=1000 FILE.smt2
```

`scripts/solver.nika run` takes only bare engine names (`new`, `fm`, ...);
the spike called the rod binary directly with the settings. Letting `run`
pass `new:SETTINGS` through would make such runs part of the rod.
