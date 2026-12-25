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
| `market/` | Cornuéjols and Dawande's market split (#4019): m = 2..4 equality rows over n = 10·(m - 1) 0/1 columns, coefficients uniform in 0..99, right side half the row's sum, four seeds each | `scripts/solver.nika market`, deterministic; status from z3 where it answers (none for m = 4) | the repository's |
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
listed paths), and copies into `DIR/qflia/FAMILY/`, `DIR/qflra/FAMILY/`,
`DIR/qfuf/FAMILY/`, `qfuflia/`, `qfax/`, `qfalia/` and `qfbv/PART/FAMILY/`
every `.smt2` whose `set-logic` is one of `QF_LIA`, `QF_LRA`, `QF_UF`,
`QF_UFLIA`, `QF_AX`, `QF_ALIA` and `QF_BV` (`solver_fetch_logics`) with exactly one
`check-sat`, no `push`/`pop`/`check-sat-assuming`, a `:status` of `sat` or
`unsat`, and at most 1 MiB (a larger file is refused before it is read). A
file whose content an earlier source already gave is left out. FAMILY is the
SMT-LIB family directory (below `non-incremental/LOGIC/`), else the source's
name. PART, for QF_BV only, is `mul` where the file holds a `bvmul` and
`plain` where not, so that `compare` totals the multipliers apart (the
baseline of #4449). The run prints, per source, how many it took and why it left the others
out. Fetched on 2026-11-17: 578 QF_LIA, 519 QF_LRA; the four logics of
the EUF lane (#3895, #3897) on 2026-12-20: 24 QF_UF, 25 QF_UFLIA, 346 QF_AX,
31 QF_ALIA; QF_BV (#4254) on 2026-12-21: 285 files, 74 in `mul/` (all
from vik's sample) and 211 in `plain/` (25 p4dfa and 20 grsbits of the
2023 submission, 166 of vik's sample); the 22 files of the 2022 submission's
`20220315-ecrw` carry no status (the Taken column counts the 2026-11-17 run).

| Source | Repository, commit | Paths | Taken | Licence |
| :--- | :--- | :--- | ---: | :--- |
| `seeds` | <https://github.com/testsmt/semantic-fusion-seeds>, `93029d5e832fbba80dcda7e6032e60fbc861ed39` | `QF_LIA/*`, `QF_LRA/*`, `QF_AX/*`, `QF_ALIA/*` | 663 | no licence file; most files are SMT-LIB's and carry `:license` CC BY 4.0 |
| `smtlib-2022` | <https://github.com/SMT-LIB/benchmark-submission-2022>, `81a39628827f61fbd74c6f3e67feb5c1b740d2f0` | `non-incremental/QF_LIA/20220307-SMPT/*/RC-00.smt2`, `RF-00.smt2` (one file of each kind per model), `QF_BV/*` | 362 | CC BY 4.0 (each file's `:license`) |
| `smtlib-2023` | <https://github.com/SMT-LIB/benchmark-submission-2023>, `7f993a017850ba547c6ea19a1bf3b54adf54a449` | `non-incremental/QF_LIA/*`, `QF_LRA/*`, `QF_UFLIA/*`, `QF_ALIA/*`, `QF_BV/*` | 0 (2 without status) | CC BY 4.0 |
| `smtlib-2024` | <https://github.com/SMT-LIB/benchmark-submission-2024>, `02e00a1ad661405c438059820d82a5cf5ef11569` | `non-incremental/QF_LIA/*`, `QF_LRA/*` | 31 (49 over 1 MiB) | CC BY 4.0 |
| `z3test` | <https://github.com/Z3Prover/z3test>, `b09a2011aabe656b4a4f22c3bf13c883563fa8e1` | `regressions/smtlib-sample/QF_LIA/*`, `QF_LRA/*`, `QF_UF/*`, `QF_UFLIA/*`, `QF_AX/*` | 41 | MIT (`LICENSE.txt`); the files are SMT-LIB's, CC BY 4.0 |
| `vik` | <https://github.com/epfl-lara/vik>, `27e1d9912668cfa37c1ec95e871a96712af00c74` | `corpus/QF_LIA/smt-lib/pb2010__*`, `pidgeons__*`: the pseudo-Boolean set (#4018), every row over 0/1 columns; `corpus/QF_BV/smt-lib/*`: its sample of SMT-LIB's QF_BV library, one to a few files per family (#4254) | 3 | Apache-2.0 (`LICENSE`); the files are SMT-LIB 2025's, unchanged, CC BY 4.0 |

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

## SAT Competition 2025, main track (#4071)

A fixed sample of the 400 files of the SAT Competition 2025 main track, as the
Global Benchmark Database (<https://benchmark-database.de>) lists them
(`getinstances?query=track%3Dmain_2025&context=cnf`): 128 files of 82
families. Chosen once, on 2026-12-19, by this rule: the families and
statuses of the database's `meta` table (`getdatabase/meta`, columns
`family` and `result`), only files whose `.cnf.xz` is at most 2 MiB (by the
host's `Content-Length`, so that several runs side by side fit in memory and a run
reads its file in a moment), and of each family the two with the smallest
hash. The size bound leaves out 118 of the 400 files and 18 of the 100 families
whole; the sample is the main track below that size, not the whole track.

`tests/solver/milestones.txt` lists the files of this sample that must stay
solved, each with its SHA-256 and a budget of conflicts; `nikaia run
scripts/solver.nika -- milestones` checks them (`docs/measuring.md`).

`nikaia run scripts/solver.nika -- fetch-sat [DIR]` downloads each from
`https://benchmark-database.de/file/HASH` into `DIR/.xz/` (default DIR
`target/satcomp`), checks it against the SHA-256 below and writes it
uncompressed to `DIR/FAMILY/HASH.cnf`, headed by `c EXPECT: STATUS` where
the database states a status (`unknown`: none). `compare --sat DIR` runs
them (`docs/solver-research.md`, section 7). The files are the
competition's; their licences are the submitters' (see the competition's
proceedings).

The solvers, each built from its GitHub release tag with its own
`./configure && make`: kissat `rel-4.0.5` (commit `33c079a7`) of
<https://github.com/arminbiere/kissat>, CaDiCaL `rel-3.1.1` (commit
`601d873c`) of <https://github.com/arminbiere/cadical>, named by `$KISSAT`
and `$CADICAL` or found on `PATH`.

| Family | GBD hash | Status | SHA-256 of the `.cnf.xz` |
| :--- | :--- | :--- | :--- |
| `algorithm-equivalence-checking` | `1a92907cdec0528583a8f49a818b406d` | unsat | `ee2b5056bd927b99fa61f0bd808c5706e36934a3f91eca300b2bb89ad2b4887a` |
| `algorithm-equivalence-checking` | `389bb0a8f3568f4bd0e71771df9093c5` | unsat | `02ed1f1ccbf47cf30c79086f7926d7271523abfc668777562efa65144ad311a8` |
| `argumentation` | `00d5a43a481477fa4d56a2ce152a6cfb` | unknown | `5516ab2104fa98ba89fbb512f2bc5adf24f95ead37e82482be595c2c8c1114c2` |
| `argumentation` | `16564a6acba6b9fc887c447d4e507767` | sat | `3ee6c6db49c2d64d13121d47a59e4783ae5525d96c9668ba72c1e1ff6d75b5e0` |
| `at-least-two-sol` | `4ba2c1aa580b6497df6baf5e7e2c87be` | sat | `6e445d37403117ed8a06fa72c7fc6efc0fc8af4511843baf1091825aa961427d` |
| `at-least-two-sol` | `cdf559a186b55457ce49516ec323e907` | unsat | `f5dc4bf7ffdf897ccc85ff8ec4e400ef23d2950ed688f0bd41a11c43d1c4c4d9` |
| `battleship` | `d88c6afc13cdad0e2c8371a879692b39` | unsat | `90c76e7471c9e58bf13d7058d96dbe957b396e9e77bf103643234dafa46d8918` |
| `battleship` | `ed6d842f96d10f3400bce251f9e95bfb` | sat | `8e0afa2987ecc851e0d2930884aaa3079ec4371c1c53c76e6b7a295afa500b74` |
| `belpyramid-puzzle` | `0205e2dffaef93a90c239df31755f2e1` | unsat | `b23712b22c24f96bfeeda1fb8fdcd32dbc39c8f37d2f8ba49b69b79829875395` |
| `belpyramid-puzzle` | `09cd83e233380d0ba1fc56cee88367b1` | unsat | `03d81a900d1f6481daec12e2539de6139cc1579d7fab571ceac02ec68f8b6e99` |
| `bitvector` | `9b5f767eb5c14eb888d51acf70e045c8` | unsat | `f97ba00a4c448f87c14bfd0897aa2d289f5f1294c3294591f3af1aa915fac288` |
| `circuit-equialence-checking` | `b18b24418dd863c1d631698d7d45041f` | unknown | `98a8e4c5def6bbdb3ea886f766c74cd65785f499512a0d291aab50f76dffcec1` |
| `circuit-equivalence-checking` | `16ff47a05b769ed6a04c7175cfc6da55` | unsat | `954a8c78314ea43845f369e06d6054768c6ee1a36a22aa88c67e179baab86c7f` |
| `circuit-equivalence-checking` | `31e843c53a76ff3961935ad55b953298` | unsat | `ace45c2ab530ec0af551b587130f0ace4b191cd38d06fd0ef2e02706410a11be` |
| `circuit-multiplier` | `115fa7f61704bc12b2373aa471bc434f` | sat | `17fef950ada4c4c0300a373061f13827ed2a4137e6e3cd851a4ce25e175b9d0c` |
| `circuit-multiplier` | `9ea8deb8313d93e60743638909f37d6c` | sat | `31584e8d74782eb3c3154b401bb4420aa40981b91543d2e2b2f66db8e9a3cce2` |
| `clique-coloring` | `06d2ca2ee0b47f00d93090495f7fd4f4` | unknown | `83ca8ac2ed81911682710b01ce8657bb4aa51453b22198d518be855868aa4948` |
| `clique-coloring` | `110f8eb8b9b80204fe955ea0973bbb00` | unknown | `fcda61076695cc9f09fd4dd1ba302ddb72bd6fab04d29612c04d4c5bc6be4fea` |
| `clustered-random` | `6d35bab4302bc221fa2c9234547b848b` | unsat | `8b4491cde25f3f2635eb9aeaabc68b01481c6db16360c5193d4fcb763508dd1a` |
| `coloring` | `08d56c03e6561f6b9bec2e3f344ea3de` | unknown | `8d24b32a0cf912b3e347e690f7c323ca7531c0a832ee52850bdeda1cb733b43f` |
| `coloring` | `b1c8eaa002ac2fa1c8bfd1002738e78e` | unknown | `d78fc0c4dccd2f66bb33ca6ec79385151baa81e24e4752ec23ea98aa5d991b79` |
| `coloring-clique` | `292bedf65cee7cc38fe8b2725eb50868` | unsat | `975d48eadfc208290d6f7791259296affccc9b63bf8a8adc03ded9f23fafa3f8` |
| `coloring-mycielski-graph` | `482295be38dc1d63a16f3cf649ef7ef6` | unsat | `cb5c5b430c0aec0855e5ff68e9d1a10d1b5a4f2e4b42e7ed9c3a047b507985f6` |
| `crafted-cec` | `0876c518e5653369e20fb1ee0bb8db40` | sat | `12b8a49631d93bdd23fbe986c067eb0d494da9391ca3216e4a58954cffb7b04a` |
| `crafted-cec` | `e7addace716ccd5c16ff9a5650869465` | sat | `90a08e72b333a77ecd00050b648e2a873e2dcf0438b83a7b4a9d716f0aa2ee12` |
| `cryptography` | `99718c1729a8de3347a9946f1836421d` | unsat | `2821c8f6f2adedeac3b4ecf0c6ad9748abf51ac64084ec6bb70e59316b4ed43a` |
| `cryptography-simon` | `84282cd481f7614f444951064c707030` | sat | `3e7f873b6d464e51e220d3555d03cf43c18c6cae40e3d079b57d781e0eedda21` |
| `cryptography-simon` | `8af30680e9329ae30c2cdbece636c470` | sat | `c4c275e408889337d5c9350ea2dcca9198b1cff24f75c92136ba874f3351ad93` |
| `diagnosis` | `24075575c3dbd9e9eae948dd2241b029` | unsat | `5f4f3b221bb0e7f4e09c2dd51c33bd40b57027d52a629f99f64736f3c497b53c` |
| `diagnosis` | `9a839badecb20dcf505ec79eedd3753a` | unsat | `4f9bcb92bfdf1db6b2a0825707b2f3a12a2ff97fcf459411ea94129407f88d7d` |
| `discrete-logarithm` | `0ae917c2e0c1d39cbe411c29b2f5ff08` | sat | `ae23202ebf6de47a653fb74430a7603e155a321f2826929864e9bfb69c41ebbd` |
| `edge-matching` | `64cb3656e0c03b3db7033ee9b987f280` | sat | `ec2125cd0abeedb9ce41ec5bb554e3bfb88a7303e0cafbb92324b0bef30b4b24` |
| `edge-matching` | `cbd0933002d6c4ea99ceb47bb0c3f4c9` | sat | `83395eafd0ff89d7b189edef07afcb3c3005c1a31e144d5f9ba2da63122763be` |
| `ensemble-computation` | `67aa1a256f92020dccdf66b235de3986` | sat | `61362e4ceddc821280362e30e7631ace4b81438104880fce45f7dcf437c5dbee` |
| `erdos-discrepancy` | `9dcbf221b8d2bb01f30bcca283f3608d` | sat | `0e952d16aa8f4f177180bd1560bcf19c0e0371586bc98d4194ab20d396a5239d` |
| `fermat` | `e207ba2df64495327f715e08155a220f` | sat | `50ebbae04a9296120541d04becec094f3184739730de69b3de3d6b53d7980c75` |
| `fixed-shape-random` | `474e9594ec7885cb1bebf66073eb2de2` | sat | `9b1429f1d19ec95f894583e32cbb0a0a0342b44ce122d536a45aac7401e95e7b` |
| `fixed-shape-random` | `4c3001f8073986116d98084dde70da05` | sat | `deb797715255bbb783bf57f96d8249c9a69df8381a1dd3494bf11250e4fae1f5` |
| `fpga-routing` | `1890f49a43a94b97828528b68c32b78e` | unsat | `665c42979810e10eef32e9bf1a81b6cf85a35bd055d3b95ed0b85e661a5a64d3` |
| `generic-csp` | `36ba44cf208034e2c8e84a1971b9bfd4` | sat | `e91daf24b658156203e9afdd7d173b29b9ae1416a1e0038a11eef589686133f6` |
| `grandtour-puzzle` | `3f67f6767764855e516e5394be1145e5` | unsat | `cae3e3d680e0d57cfa7ec9df9fc3cb202a4043b9f77f30b1de730829034d9af4` |
| `gray_codes` | `43687a48fb119ca61b47c2fc69a71e7d` | unsat | `963cc2e9962f4dae0402c163a0612593bbb99e95c96f74caac18df248632508e` |
| `grs-fp-comm` | `3ef7fa06c6380f12cfe2970873da6fb1` | unsat | `e397adf277d1bffee94e5240642988c4bdedcb5013351f15da58ca6d49d62fb6` |
| `grs-fp-comm` | `56913ff910c49dd5010653720970d944` | unsat | `1fd4c32217f4e06f7305fb973086be4a905a7c4028971808add8d80948031fb5` |
| `hamiltonian` | `22df1827e3253fc824cc7ce806d75e0a` | sat | `6d80416a88114f7a0b1116d0937d961fd6d80dcf23af0d8128243bb6a0c49355` |
| `hamiltonian` | `695d8f6a2ee6e89e5a4f5d94abc3aca6` | sat | `1c49c1f69a5a348ef3299ecb5f999e6faae4e22c4f87d2ddb2ce0508d824a6b5` |
| `hamiltonian-cycle` | `334aa882de28856fc8c75885285d2a3c` | sat | `7ad73ec0592c30a3428b826db39a17cbac457b8e96577f8d5da48802138c6799` |
| `hamiltonian-cycle` | `9da32436de386f3b4f8e6ec1db552349` | sat | `2d1ca6e9397daa612408ee9d2feac3694db63c52caf6265c2b6d5e01e8730231` |
| `hardware-model-checking` | `3b5d7ec347010e177bfa04b298fc75cf` | unknown | `3ce464fb9cf39c7818d4da76def8c5a3cdf3f6a2c270eeeb4d264873e026686d` |
| `hardware-model-checking` | `51482a5b06b055edfdca576d654ce191` | unsat | `bec3284f6db304502fc90d515777ff4a2fb0d3698098f65a205a6b06408f9ec9` |
| `hardware-verification` | `d672bdbca3b1fb26d585e78add79537e` | unsat | `050f7da1ffe3ca3d171bb335f9ea8782c8631b73a5a4b2677a86f61a11a469b2` |
| `hgen` | `2d0c041c0fe72dc32527bfbf34f63e61` | sat | `4174d1ca42ca3e2372ffd92a513866294ee49ad5cdd7162deed59f189d5fa888` |
| `hidoku` | `6147e666b75f603a4c4490d21ab654cd` | unsat | `8eabe9bcdb65590fb763eca5d712e6d34de230a0e25a5c0df403ccd1e8e3d35f` |
| `independent-set` | `2bdfcf23ac1829912a408402a540972a` | unsat | `377cd6b8ed344fcd44e68d96f82654abd70c7ff31a86f471471fd2f4b49c2238` |
| `independent-set` | `41f507717c7c4553d23cd0cd1fc40104` | unknown | `e45d3306809516e004f33fb681d81fee48ff6891e8c14a7764ba6c3fd35a1639` |
| `independent-set-reconfiguration` | `27570c6780aaade3dc771c6a12534fb8` | sat | `aaca7b9d844cfdafe565be6e71595ec503cb00c5360312d600fad6b927168380` |
| `influence-maximization` | `931621d9964e9d0cd1c4001822015c92` | sat | `1e351f845f2226ae845faa308795c29c86a05f4a907e102d44fdb3379062ccd2` |
| `influence-maximization` | `f32bb347996c351bc3e9a91c58e8601d` | sat | `0dff30da0350ef351bfd042c4e6aaa2b2c8d3c2a973dcd01a6b0249627865930` |
| `ktf` | `86173292a2c6a506acf27a81db853bb5` | sat | `a09d37402c1e84a188153566e7fb88312ad21acce93bba2222f9f0cf3ef352fa` |
| `maximum-constraint-partition` | `53c21f3e78f060883026b5a12ba691d8` | sat | `9cb0925feb9f8d9f4e34be206429131db7c50161353e9b733ff0a1d305625337` |
| `mechanical-master-key` | `395829127ec213c2e69a6a13dda3623b` | unknown | `ccd1a21856918002efcaeda99966a61f8967eb1166b65daae3c68d23bcefd4aa` |
| `mechanical-master-key` | `3cda1cbfbcabfc71ece7961d4d6ad1bb` | sat | `001e2ae6f1387e3c274d7b24aa9020fc4105eb6adaeaf476df61699b8e7fdd61` |
| `minimal-disagreement-parity` | `0c9bcbc815cf0f109b7aeef3fbffc42d` | sat | `d9ba851e03acd5a3894d1a01ce8fab070a7559404a47159b352ee7fc57173234` |
| `miter` | `1d90be3e37a42432d281cf6c1b8eae4b` | unsat | `e47aeeddb440f5b3d20220c25c207ee54e6a47291ffbb907be4067c8dfba457b` |
| `miter` | `539a1f4e4f7a95ab0ac55df50445cceb` | unsat | `35925f30427a62e391efd4bbae7e0e140709064b45a8234b9178306e4195b714` |
| `modcircuits` | `d9320e4dbba0f8bd699085f61a98ff5c` | unsat | `58fe8e132fd80b8fa9abcca723c668989da84998fb3159382a007ca3c239fc6d` |
| `multiplier-circuits` | `362d153b4162127bc42796180110f483` | sat | `a83dd83ae2e5885c4eedb0c4380e5d8c35efefa9e46c5be55e9525183464a687` |
| `multiplier-circuits` | `90bec6dcf2399d7c7f73acba44a8641e` | sat | `929eb74f0adbb4073c572e7bcf3bb18a57d512f35dd7f750a67483c30d119a02` |
| `multiplier-equivalence-checking` | `321732c1a401ff109b2f2b447e3dbe5e` | unsat | `9a386fb0999f2dc6d889779cf9ae82a8d7b28ec2dff6190c67c77b8d7f71f33e` |
| `multiplier-equivalence-checking` | `418b8aa42088cb0b1d85014dfa285b25` | unsat | `e0cfd8330b440299e876286e515708824c3ca37f4f3e15e6e5866b38a342b41d` |
| `multiplier-verification` | `03e852aa864cfe6eb49c264b462b8157` | unsat | `5969d24076703426a60e0fced9b3b757a572a9d62f668e976960852aa40dcbc6` |
| `multiplier-verification` | `3ec81fcaac5a1da8a6ca4da0b9d8eb02` | unsat | `104a39c466be32edb518ecaaebde3548db372a3857b3987191c2c46ab0763214` |
| `mutilated-chessboard` | `45742d067cc851edc1201d8a02586eac` | unsat | `8e8b0b26ab60e7f5afee81a48d3279454a157235fa2ed6e35fa4220ba14fd05e` |
| `oddball-weighing` | `1c30806c5aa9cd54bf823c20fa078243` | unsat | `9d9958f712ff15e7f124c1efdce5e16be12db528947b34cf0f175b5342c91572` |
| `oddball-weighing` | `296fd43ed40e242875984420f29be73f` | unsat | `94b4054482ad153508d0574004c251c4f2a311633acf2007803666297b61c70e` |
| `ordering-principle-xor` | `22c8d6aa86d51e15ef5ab37479eda22b` | unsat | `e2b04ee0e5224d6228eb0729f0df6d6514e9b3c1b37c2a7b34a4d238f534ffb4` |
| `ordering-principle-xor` | `4f4d22ce7643079412975a662e9363fd` | unsat | `390e557d765ecfa3c32dce84226ec14251b3813c322eaf3768c04e164976f7e2` |
| `p-center` | `1a936d41e3439d602c3ddcf96458a38c` | unsat | `78937c14cd3d0e4db7f9075eda8e591f3afde30c3a9c0bf1c457a80dc7d797b0` |
| `p-center` | `2412325e3c099453b99c87864477363c` | unsat | `799a2f14cce369666563af53e2dfda3bf0675f4cc2457e71d47104fba7d6e1b2` |
| `pigeon-hole` | `6f40bd5ac85e2a53b392d8f0369e7f1f` | unsat | `4988a54c3d43ffd45cdde46c6bdc7691463689254c25a3c0fa604447ae45f9c5` |
| `planning` | `16c999d046885c8e51f196e60c34d966` | unsat | `f8a066f2eb326f2cf1dc48c381fac48886a6f18495cbb33047828b01e6bcc66b` |
| `planning` | `21b173943af57eefaac5e88bfa2662ad` | unsat | `73e4c06a0844bfbb00677c85bbc7acdfc7066cdd24ee242e98dbb55fab2a878c` |
| `polynomial-multiplication` | `557d7d4db5399188f62bc39598c6d868` | sat | `e5c6ac154d0701105b1b9103adc2e108c6c0f42030432c54d1283e32aa0e909c` |
| `polynomial-multiplication` | `7e58b502cc9dbef5f76d5161fb9a09b2` | sat | `fb383c03d6fe8b5b54dea56b36c34b43d0b0a8db0cef0ac105150227f17377fb` |
| `purdom-instances` | `d07b717548b8c9c1477dd7f4a650bdf7` | sat | `c591630ca0a4526ee33e6f783254eb16181aa322e069bc9fd702ddc2895dc80e` |
| `purdom-instances` | `e318e2ac78b473091c3c2197afd7fc98` | sat | `511f8c0fae765826e8101c141bc350de91434cc84ff04bf5e036c95852cfbd84` |
| `puzzle` | `a2fe3213d50b3bc297e3f7606c921128` | sat | `cccab96752502b77ff421fadaa12606eabfaa1d5d6be8a7bf2ba8e86c8f70a11` |
| `pythagorean-triples` | `4c7e09f077026b9ee3900bfed6825fbb` | sat | `3698e277cbb8186b94f19df6bc8c919e30d6c27ba24fd4197d4ee47b681819e4` |
| `quasigroup-completion` | `1e0d58c7e52319b3b17e343ec7ca6de5` | unsat | `9d950c478a6f1a46256bdc75a1c5611642363577fd7c9c675a44324339ace2a2` |
| `ramsey-numbers` | `04648cef5bed430ab6429991fa9e107d` | unknown | `1936e6d398bbfcff69f8f2e8db9c6aaa3331564cb9c0b19fd3758154cf054cbf` |
| `ramsey-numbers` | `1b84df53843ecd90ec8c3c7a01cada6c` | unknown | `27d2a226c53e216650f48920c267fd57a6cbcf6573358f3e9b2cbcfebcf5c6e5` |
| `random-circuits` | `849950561ddce887c78fef773dccfa80` | sat | `65620a0618ae731ffb210e079df0724cd47f19ff5ec29b0a944b25bb69da8b58` |
| `random-circuits` | `e7ee736cb1d140b3f70c6f519097aa32` | sat | `df045b770f9c621b5176deee5aa1ef4bc6704933cb4ed0b01ea7d754140395db` |
| `random-csp` | `72a033a7a86f1b89b1bdd8e28a97ecdf` | sat | `2c5cc0511ff55203e99fbed81c556045cad2c1c9cd59c48d55cb0308c2911ff0` |
| `random-csp` | `9b998be0c639d06988c4902eb125c0b7` | sat | `11f968a212938cdb46ce977a05079d20611f32d4af5fae1f8ab5863ddbe1d80a` |
| `random-graph-xorsat` | `b5431f41e3264c64508c30da215c69c6` | sat | `4509ff6fc412b8bc7e7785d9b85a3e9c9968e42617bc78fcc39ff0feb522abfa` |
| `random-modularity` | `59fc779feee4390b57502814d424e0d6` | sat | `d22ee74f287e515c78445479e9afb99a69a5fdef60479fb56bcbce281846feaa` |
| `rbsat` | `780b0c9b5aed38a127f61c6aae7287aa` | sat | `da8c2a27aa6ad3550c6ee749ca342ce8378fab26fc559125498e0ebc2543b31c` |
| `rbsat` | `a8608545f9ae0462c7426e71a0e3e634` | sat | `9a231ae7bf89cdaf3266d8798c3c4d8b42e61d262d1d6507cacf6c8eaf8d2ed0` |
| `reg-n` | `46355da785714f239393e7630020cae3` | unknown | `875fef94217153d34f7d68bf1f15bcf8f348e24819f568253a0744d05ae67176` |
| `reg-n` | `82851650dea77d44864b3fd8ae387691` | unsat | `d655e50b325e35989789c35e8d5453a243f3a60becdf5aae39b89a00bfe66bc1` |
| `relativized-pigeon-hole` | `cb950b9accfb53eb98f77b0f995ac0ae` | unsat | `6b19c790a3f1f2d19f713b4d434ad785dd0e8e0d327cd8d1e693c2144db310d3` |
| `relativized-pigeon-hole` | `e12874b16df577b301608d03731595d8` | unsat | `a879ae474220e776ed9d6ca4a2f65397df5e6305dde120707bfeb6832302dfab` |
| `rooks` | `062f58e44eb73f9274b57af5092cad90` | unsat | `8e716a262ce555f5d9d785844902e28a7c72992c54dc4942f82359c58d17054d` |
| `rooks` | `1b3c7ac17705be94daaddb5f5ae4816b` | unsat | `79f44aad5f7dbc2441e0d3e8de8b9b2efddfe9487ef7b3f1742b6206f2319c6e` |
| `scheduling` | `081f111af59344b61346367a930e24f6` | sat | `244ee1d6a21b0ebf8c0d261aa4391a0ad039273cfafd23861c168040e645df55` |
| `scheduling` | `0e1d562093d5f4fc9013cf4a14a03f70` | sat | `e56a8b6d9099fab4950ca38c9c759958d9d7c31ca8bc0ea78fad5238d7d67382` |
| `school-timetabling` | `1d18837c0ced5c18a3a4693993e61728` | sat | `f478e87edfd222efbf22706f73c89fefc5ff2291c8fffbcd8266edd8c73cc0f1` |
| `school-timetabling` | `24bde22f729a988fb2394b644cb60d39` | sat | `94849afe4932ad93f37d2d06870036a8a065d2b440462cf5581f8ed80475f2dc` |
| `set-covering` | `0ccb0f855352783a972be45188bf3164` | unsat | `3149dfc1af82ac224050808cfa7b6207fa9a05122ff248ac37aa589c7c20290e` |
| `set-covering` | `663bb5659e42c2c75f74354f48895302` | unsat | `eb84d3ebb7d046ecdebc22649b362e782e0793eb8f626c68b5c9bd7fbedaaf1a` |
| `station-repacking` | `a2ca167a8fdbf165f40b5d6dee94b040` | sat | `3eeb818cdb491467cea3dd71c9ee94f5496482ba377b10b5392967204d1673a1` |
| `station-repacking` | `e2d2b011b0805782df6adba648db92e8` | sat | `d5f21300bd7feacab1408ba082d592960d3eda2e2b3beb1b06f9fec58ff24946` |
| `stedman-triples` | `6cd9571bc71cc0c3fb08aeafb9ca37e4` | sat | `752c469e47957b1a1ba59a2ed95eb76891bffcbf8c1eac4cc9e87027e36f2bad` |
| `stedman-triples` | `85ba26d796de9ad740ce5a6813488fbc` | sat | `0d5e36a81f678268dfc4c25041cb34deb72c22ad524a953d0483039089fbedfc` |
| `subgraph-isomorphism` | `5c29ccca91235475f762f4b106f804f2` | unsat | `77b8aad0d15ffcaf23e1b307d940d4024eebb72337eeb2c299035bde6ff5cd30` |
| `subset-cardinality` | `b628043a07c5576dd6cd21c9d73a69e0` | unsat | `e8a50ff8f87171b23773a4271274aef0880d8ee624dc795bf59efbbea6bb2d21` |
| `sum-of-3-cubes` | `7a044c997ede14d00002f1db39d45170` | sat | `4df726b5502c2a19d28f7c250aa84a39ffc7f4a136b20bff5435ed7b803a6d7b` |
| `summle` | `6ef090a10c10352090100af7b6654c31` | sat | `3665f5c5744e2aa4e93aaae4d3516822f73bf8369f6b133330f25a53d1394098` |
| `termination-analysis` | `ad9eb96bac59319fc2f7daffd1f961f8` | unsat | `7a8ddb3bb2216e436bad6ba6e452e011d06b12468df8281aa3ea52b4b71b7477` |
| `tseitin-formulas` | `41d14756a06872844577fc0abddb58aa` | unknown | `59a4672e69ecf88b7311a4f6e29ec9c6dd7cd208e6aed747066db95d14f94bdb` |
| `tseitin-formulas` | `42f1311ce504db8cc0cb590a568da20a` | unknown | `497cb2a80a83773164c22e4b806a50d043a2c789deba41ce8d0ab684a481a2f8` |
| `unknown` | `967b58fea99a99b8da592d3e2fe7139b` | unsat | `879c3878de403eb0756d71e818188081d5aa42db32dfb9817e97d94797f90b2f` |
| `unknown-cases` | `2de9b79919882078aea76f297fc923e5` | sat | `e9db954291b89b857298d83e823d0054c7326e4e3972a0ce12e03938bd51289b` |
| `unknown-cases` | `3bfa92996634d2ddc6c0568bba9a0f99` | sat | `b1126cbeac52353c819ad52f0e3d287932978256b60ced9f5ff2f51295084147` |
| `waerden` | `465795fa2641c616ce76de8501672a19` | sat | `56d07d7be631e0a4f53e0431c19afcce52c8e41cf67642e2371dc11020bb3364` |
| `waerden` | `57b478982ee9aba245ba792452b18fe3` | sat | `b7f862e1e81b807ec82e563d78fd88cbd8a97bda4e49afd8479d3ee0b462853b` |
| `xor_op` | `bea83d274b1c57b2171b380e34fd645d` | unknown | `0fca27a7f0cd498eae5947e1d0bc72754a4b38e505b678049f5f4bc4ded72af6` |
