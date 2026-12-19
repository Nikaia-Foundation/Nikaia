# The measuring rod's sets (ADR-270 D17, #1281)

Run with `nikaia run scripts/solver.nika -- run tests/solver` (the whole) or
one directory. A file's expected answer is its `(set-info :status ...)`, else
its `; EXPECT:` line.

| Directory | What | Origin | Licence |
| :--- | :--- | :--- | :--- |
| `smoke/` | three tiny files: one sat, one unsat, one the reader refuses | written here | the repository's |
| `pre/` | four tiny files the preprocessing (#1283 item 5) decides: gcd, fixed column, tightening | written here | the repository's |
| `stress/` | D9's four families plus `blank = 2·n`, n = 1..12 (parity 2..12) | `scripts/solver.nika gen`, deterministic; status from z3 5.3.3 | the repository's |
| `qflia/` | QF_LIA, non-incremental, under 64 KiB | see below | see below |
| `qflra/` | QF_LRA, non-incremental, under 64 KiB | see below | see below |
| `sample/` | the fixed 50-file sample of the SMT-LIB set below (25 QF_LIA, 25 QF_LRA), run in CI by `tests/compiler/tests/solver_sample.nika` (#1338) | `scripts/solver.nika sample target/smtlib tests/solver/sample 25` | per family, see below |
| `compiler/` | the compiler's own questions (D9's set, #1285 item 3): 4884 distinct normal forms the bounds walk and the prover ask over the tools package, 3014 `unsat`, 1854 `sat`, 16 with no status (unknown to both engines); file name the `nikaia.proofs` key | `NIKAIA_DUMP_QUERIES=DIR nikaia lower-std --bounds`, status the compiler's checked answer (Fourier-Motzkin, then the new engine) | the repository's |
| `regress/` | files of the SMT-LIB set below that a fix brought within the limit, run under a 10 s wall-clock limit by `tests/compiler/tests/solver_regress.nika` (#1961), `sal-` and `spider_benchmarks-` also alone under 1 s (#1967, #1968); `rings_preprocessed-` also alone under a case budget of 65536 (`--cases`, #1962), past the build-time 1024; the file name is `FAMILY-` and the set's name | the SMT-LIB set below, unchanged | per family, see below |
| `exact/` | files whose numbers leave `i64` while the reduced result fits, run by `tests/compiler/tests/solver_run.nika`: two sums of fractions (#2013), and two files whose simplex rows are combined in double width (#2307), named `seeds-` and the set's name | the sums written here; `seeds-` from the SMT-LIB set below, with a comment heading the unchanged file | the repository's; `seeds-` per family, see below |
| `malformed/` | files that are not well-formed SMT-LIB, each with `; EXPECT: error` and no `:status`; `scripts/solver.nika run` counts one solved (`refused`) when our engine answers it malformed, wrong otherwise (#2258); the oracle skips them | `pysmt-issue_159` (an unbound name in a parallel `let`) from `qflia/`, `regress0-parser-issue10813-1` (`5/0`) from `qflra/`, both from the sources below | per family, see below |
| `bugs/` | disagreements `scripts/solver.nika fuzz` finds, with the expected status (z3's, or for a status-keeping mutant the original's); none committed | generated | the repository's |

## Checked against z3, nightly (#1989)

`.github/workflows/z3.yml` runs nightly and by hand. It is never part of
`develop`'s CI. It installs **z3 4.15.4**, pinned: the release asset
`z3-4.15.4-x64-glibc-2.39.zip`, checked against its SHA-256 in the workflow.
Every z3 answer is under z3's deterministic resource limit `rlimit=50000000`
(`solver_rlimit` in `scripts/solver.nika`; the largest file here takes 6.7
million), with `-T:30` as an outer guard. A query past the limit is
`unknown`, which is never a failure. The workflow runs two checks:

* `scripts/solver.nika oracle tests/solver` asks z3 about every file that
  states a status. Each disagreement is printed and the run exits 1; z3's
  `unknown` and `error` are only counted. An error means z3 refuses a
  command of the file, so its answer is to another query and does not
  count. Each file z3 refuses is printed with z3's reason and our engine's
  answer (`PATH z3 refuses: REASON; ours: ANSWER`, #2258), and the closing
  line splits them: ours agrees with the status, ours refuses too, ours
  otherwise. With 4.15.4, z3 refused 12 of the 5029 files: cvc5 options
  z3 does not know (`ite_simp`, `produce_abducts`, `incremental`,
  `approx_branch_depth`, `replay_early_close_depth`), cvc5's own `int.pow2`,
  nonlinear terms in a linear logic, and an unbound name: in
  `pysmt-issue_159` the second binding of a parallel `let` reads the first
  (`(let ((a x) (b (+ a x))) ...)`, where `a` is not bound), and in cvc5's
  `regress0-parser-issue10813-1` z3 reads the literal `5/0` (a zero
  denominator) as `5` and an unknown `/0`. Our engine refuses these 2 as
  malformed, which they are: they moved to `malformed/` (#2258), which the
  oracle skips. The other 10, all in `qflia/` and `qflra/`, our engine
  answers as their status says (`oracle tests/solver/qflia
  tests/solver/qflra`, 2026-11-19: `10 refused by z3 (ours agrees with the
  status 10, ours refuses too 0, ours otherwise 0)`). First run by hand
  (2026-11-17): 0 disagreements, 0 unknown; `fuzz 300 1`: 1800 questions, 0 disagreements, all decided.
* `scripts/solver.nika fuzz N SEED` (the seed is the run number) generates N
  random queries. Their size budget (variables, assertions, coefficients,
  right-hand sides) grows from 1 to `--size` (default 8). Each query gets
  five mutants: `shuffle` (clauses and atoms reordered), `rename` (variables
  permuted), `scale` (one atom times 2-5), `redundant` (a clause the query
  implies added) and `negate` (one clause negated). The first four keep the
  original's status. `negate` is asked of z3. A disagreement goes to `bugs/`
  and makes the run exit 1. The run prints the command that repeats it, and
  per size how many queries z3 decided within its budget.

A disagreement is looked at by hand: a status here is not rewritten
automatically, since a wrong expectation can sit beside a wrong verdict. The
ci lane checks each run and files what it finds (`docs/supervisor.md`,
*Lanes*).

## `qflia/` and `qflra/`

* **cvc5 regression tests**: <https://github.com/cvc5/cvc5>, commit
  `00147fb17d7ed9046f3b09deee0b4951c0243b3f` (2026-11-05), `test/regress/cli/`,
  modified BSD (BSD-3-Clause, cvc5's `COPYING`). Taken: every `.smt2` whose `set-logic` is
  `QF_LIA` (23 of 103) or `QF_LRA` (19 of 82) with exactly one `check-sat`, no
  `push`, `pop` or `check-sat-assuming`, and under 64 KiB. The file name is
  the path below `cli/` with `/` written `-`. Status: the file's own
  `:status` or `; EXPECT:` line; where it had neither (`regress0-nl-issue8755-*`,
  `regress0-expect-scrub.*`, `regress0-parser-issue10813-1` (now in
  `malformed/`, its status and cvc5's tester lines replaced by a comment and
  `; EXPECT: error`, #2258),
  `regress1-arith-div.09`, `regress1-arith-mult.02`), z3's answer was written
  as `(set-info :status ...)` by `scripts/solver.nika oracle --write`, the only
  change to the files. z3 agrees with every stated status.
* **pysmt**: <https://github.com/pysmt/pysmt>, commit
  `c97c1894745f4fd4f737a3e7c452a2f3d7675203` (2026-10-06),
  `pysmt/test/smtlib/small_set/QF_LIA/`, Apache-2.0. Taken: `issue_159.smt2`
  (decompressed, as `pysmt-issue_159.smt2`, status from z3; now in
  `malformed/`, its status removed, since the file is ill-formed, #2258). Not taken: the 12
  `prp-*.smt2` (SMT-LIB's own), 150-190 KiB each decompressed, over the
  64 KiB limit.
* **Not reachable**: the SMT-LIB release on zenodo answers 403 through this
  environment's proxy; the set below is fetched from GitHub instead.

## The SMT-LIB set (`target/smtlib/`, not committed) and `sample/`

`nikaia run scripts/solver.nika -- fetch [DIR]` (default `target/smtlib`)
clones each source below at its fixed commit (blobless, sparse: only the
listed paths), and copies into `DIR/qflia/FAMILY/` and `DIR/qflra/FAMILY/`
every `.smt2` whose `set-logic` is `QF_LIA` or `QF_LRA` with exactly one
`check-sat`, no `push`/`pop`/`check-sat-assuming`, a `:status` of `sat` or
`unsat`, and at most 1 MiB (a larger file is refused before it is read). A
file whose content an earlier source already gave is left out. FAMILY is the
SMT-LIB family directory (below `non-incremental/LOGIC/`), else the source's
name. The run prints, per source, how many it took and why it left the others
out. Fetched on 2026-11-17: 578 QF_LIA, 519 QF_LRA.

| Source | Repository, commit | Paths | Taken | Licence |
| :--- | :--- | :--- | ---: | :--- |
| `seeds` | <https://github.com/testsmt/semantic-fusion-seeds>, `93029d5e832fbba80dcda7e6032e60fbc861ed39` | `QF_LIA/*`, `QF_LRA/*` | 663 | no licence file; most files are SMT-LIB's and carry `:license` CC BY 4.0 |
| `smtlib-2022` | <https://github.com/SMT-LIB/benchmark-submission-2022>, `81a39628827f61fbd74c6f3e67feb5c1b740d2f0` | `non-incremental/QF_LIA/20220307-SMPT/*/RC-00.smt2`, `RF-00.smt2` (one file of each kind per model) | 362 | CC BY 4.0 (each file's `:license`) |
| `smtlib-2023` | <https://github.com/SMT-LIB/benchmark-submission-2023>, `7f993a017850ba547c6ea19a1bf3b54adf54a449` | `non-incremental/QF_LIA/*`, `QF_LRA/*` | 0 (2 without status) | CC BY 4.0 |
| `smtlib-2024` | <https://github.com/SMT-LIB/benchmark-submission-2024>, `02e00a1ad661405c438059820d82a5cf5ef11569` | `non-incremental/QF_LIA/*`, `QF_LRA/*` | 31 (49 over 1 MiB) | CC BY 4.0 |
| `z3test` | <https://github.com/Z3Prover/z3test>, `b09a2011aabe656b4a4f22c3bf13c883563fa8e1` | `regressions/smtlib-sample/QF_LIA/*`, `QF_LRA/*` | 41 | MIT (`LICENSE.txt`); the files are SMT-LIB's, CC BY 4.0 |
| `vik` | <https://github.com/epfl-lara/vik>, `27e1d9912668cfa37c1ec95e871a96712af00c74` | `corpus/QF_LIA/smt-lib/pb2010__*`, `pidgeons__*`: the pseudo-Boolean set (#4018), every row over 0/1 columns | 3 | Apache-2.0 (`LICENSE`); the files are SMT-LIB 2025's, unchanged, CC BY 4.0 |

QF_LIA reaches 500 only with the SMPT family: 362 of its 578 files are SMPT
(Petri-net reachability, RC and RF of each model). The 2022 submission holds more
SMPT queries per model (`RC-01` ...); only `RC-00` and `RF-00` are taken, so
the family does not swamp the set further.

`sample/` is `nikaia run scripts/solver.nika -- sample target/smtlib
tests/solver/sample 25`: per logic, the files of at most 64 KiB sorted by
path, 25 taken at even steps, the family directory kept. The files are copied
unchanged.

The comparison (`scripts/solver.nika compare`) runs z3 5.3.3 (the one on
`PATH`) and cvc5 1.4.2 (the static Linux binary of
<https://github.com/cvc5/cvc5/releases/tag/cvc5-1.4.2>), named by `$Z3` and
`$CVC5` or found on `PATH`; the results are in `docs/solver-workload.md`.

## Counted daily against z3 and cvc5 (#3293)

`.github/workflows/bench-history.yml` counts the instructions of ours, z3 and
cvc5 on `sample/` once a day (`scripts/solver.nika -- compare --instructions
--tsv --files tests/solver/sample`, callgrind) for the daily benchmark
history. It installs both solvers pinned, each release asset checked against
its SHA-256 in the workflow:

| solver | version | release asset | SHA-256 |
| :--- | :--- | :--- | :--- |
| z3 | 4.15.4 | `z3-4.15.4-x64-glibc-2.39.zip` of <https://github.com/Z3Prover/z3/releases/tag/z3-4.15.4> (the one of `z3.yml`) | `a41b690e89c343931471506cdc6d957b6044a200fd2d240cc017432afdff7d3e` |
| cvc5 | 1.4.2 | `cvc5-Linux-x86_64-static.zip` of <https://github.com/cvc5/cvc5/releases/tag/cvc5-1.4.2> | `7eb18f8c814c36a46c5a7d003983e9cfbc4b0a9828d6dd596239291bd4cc61d8` |

z3's and cvc5's runs are kept on the branch `bench-history` as
`solver-runs.tsv`, keyed by both versions and the sample's content: while
the key is the same, only ours runs again.
