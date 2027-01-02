# Entering the solver competitions: what they ask, what we have

**Date:** December 24, 2026
**Status:** requirements read from the organisers' own repositories; our
output and proofs run through the outside checkers.
**Related:** [`solver-research.md`](solver-research.md) (how strong the solver
is, §7 and §8), [ADR-270](specification/adr/adr-270.md) (the solver),
"Solver: the open work to a solver on a par with z3 and cvc5" (#3893)

**The conclusion, first.** Neither competition asks an entrant to prove
beforehand that its solver solves old problems. SAT Competition runs a test
round on random files of earlier years and may drop a solver that does badly;
SMT-COMP takes any solver that runs. What both ask for is a form: an output
the scripts read, and, for SAT, a **proof in a format an outside checker
accepts**. Until now our proofs were readable only by our own checker. Two
writers close that (§2), and one command packs the entry (§3). What remains is
for a person to do (§4). **Meeting the form is not winning**: §5 says how far
that is.

## 1. The requirements

### SAT Competition

Read on 2026-12-23 in the repository of the 2026 website
(`satcompetition/2026`: `rules.html`, `output.html`, `tracks.html`). The page
for 2027 was not available.

| requirement (main track, 2026) | ours |
| :--- | :--- |
| `build.sh` without parameters builds the solver in the organisers' container | §3 |
| `run.sh FILE.cnf DIR` starts it; comments, one `s` line, `v` lines on standard output | `packages/logic/competition` |
| a file not sanitized: tautologies, a literal twice | read; tested |
| a model in `v` lines of at most 4096 characters, ended by `0` | `sv_value_lines` |
| the proof of an `UNSATISFIABLE` in `DIR/proof.out`, for a checker of the list: DRAT/DPR, GRAT, VeriPB | `sv_drat`, `sv_veripb` |
| one wrong answer or rejected proof disqualifies | an answer our checker does not confirm is `UNKNOWN` |
| 5000 s and 32 GB a file | the memory is at risk: the log is held whole until "The proof is checked while the search runs, so peak memory follows the live clauses, not the whole log" (#4453) |
| source open for research; a description of 1-2 pages, naming the share an AI had, even zero | §4 |
| 20 new benchmark files a team, 10 of them neither trivial nor out of reach | §4 |

**A solver written or tuned by an AI competes in tracks of its own**, and is
not eligible for the prizes of the regular track. The rules set no threshold.

### SMT-COMP

Read in `SMT-COMP/smt-comp.github.io` (`rules.pdf` 2026, `submissions/`).

| requirement (Single Query, 2026) | ours |
| :--- | :--- |
| the script's file as first argument, SMT-LIB 2.6 | `packages/logic/competition` |
| `sat`, `unsat` or `unknown` on standard output | `sv_smtcomp_answer` |
| a JSON file in `submissions/` by pull request; the archive on Zenodo with its SHA-256 | §4 |
| a binary free for academic evaluation, a description of 1-2 pages | §4 |
| one wrong answer loses the division | as for SAT |
| Incremental, Model Validation, Unsat Core tracks | not covered: "The solver answers a script with several check-sat (incremental SMT-LIB)" (#3902), "The solver answers get-model, get-value, get-info :reason-unknown and get-unsat-core" (#3900) |

### Pseudo-Boolean Competition

The organisers' site was not reachable, so its rules are **not verified**.
Its input is OPB, which we do not read.

## 2. The proofs

`sv_drat.nika` writes a refutation as DRAT. `sv_veripb.nika` writes the whole
log as VeriPB 3.0, the steps DRAT has no short form for among them: XORs
gathered from clauses and summed, and symmetries broken by a witness. A step a
format cannot say gives no proof and the answer `UNKNOWN`.

**Checked** on 2026-12-24, at `afc3bf8bbc` and with the
elimination of variables switched on, by

```
nikaia run scripts/solver.nika -- judge DIR|FILE...
```

It builds the program of §3, gives each file to it once for each form of proof,
and has the answer checked by programs that are not ours: DRAT by `drat-trim`
(`$DRAT_TRIM`), VeriPB with and without the symmetries by VeriPB 3.0.2
(`$VERIPB`). A model it holds against the clauses itself. No checker rejected a
proof and no model was wrong:

| files | form | proofs accepted | models hold | not judged |
| :--- | :--- | ---: | ---: | ---: |
| 106 generated (pigeonhole, Tseitin, random 3-CNF, not sanitized, no clause) | each of the three | 60 | 46 | 0 |
| 24 formulas from the tests of `packages/logic` | each of the three | 10 | 7 | 7 |
| 9 of the SAT Competition 2025 sample | DRAT | 4 | 4 | 1 |
| the same 9 | VeriPB, with and without symmetries | 5 | 4 | 0 |

The seven formulas not judged hold XOR lines, which no checker reads; the one
file is a Tseitin formula whose DRAT proof was not done within 60 s. The
elimination took part in 15 of the generated files (12 with symmetries) and,
among the competition's, in a refutation of 45 369 conflicts
(`belpyramid-puzzle`, 15 853 variables eliminated). On 2026-12-23 the checkers
also rejected all of 48 proofs damaged on purpose.

What the richer format is worth, wall time, one run, limit 40 s (kissat 4.0.5:
60 s), every proof accepted:

| file | DRAT | VeriPB | VeriPB, symmetries | kissat |
| :--- | ---: | ---: | ---: | ---: |
| pigeonhole 10 into 9 | 6.3 s | 5.7 s | 0.11 s | 0.46 s |
| pigeonhole 12 into 11 | none | none | 0.34 s | none |
| Tseitin, 30 nodes of degree 4 | 3.2 s | 0.006 s | 0.09 s | not run |
| Tseitin, 60 nodes | none | 0.007 s | 0.58 s | none |
| Tseitin, 120 nodes | none | 0.010 s | 1.2 s | none |

These files are chosen for what our rules are good at; they say nothing about
the track as a whole.

## 3. The entry packed

    nikaia run scripts/competition.nika -- sat target/entry
    nikaia run scripts/competition.nika -- smt target/entry-smt

`sat` writes `build.sh` and `run.sh`, the Nikaia sources, the Rust the
compiler wrote from them, every crate they need, and a Rust toolchain: the
container named for 2027 (`Dockerfile.user.2027` of SoSy-Lab's competition
scripts) has gcc and clang and no Rust. `build.sh` ran here without network
and without any other Rust in 1 min 49 s, and what it built gave the results of
§2; it has not run in the
organisers' container itself. The directory is 786 MB, 569 MB of it the
toolchain.

`smt` writes the program alone. It is linked statically and needs nothing of
the container.

## 4. What a person has to do

* Register by e-mail for the AI track, naming VeriPB as the checker. The
  solver is written entirely by an AI, and the signed description says so.
* Choose the 20 benchmark files.
* For SMT-COMP: publish the archive on Zenodo and open the pull request.

## 5. How far the first place is

On 128 files of the SAT Competition 2025 of at most 2 MiB at 60 s, ours solved 43 and
kissat 44 on 2026-12-31 (`solver-research.md` §7.25); on the 38 of them that were not used
for tuning at first, ours 8 and kissat 10. The limit in the competition is 5000 s, which has
not been measured yet. The winner of 2026 solved 38 files more than
plain kissat (§8 there), and Tactix, published since,
reports 41 of 1166 files more than that winner. A first place in the main track needs more than being
level with plain kissat; single families (parities, pigeonhole, symmetric files) are
where we are ahead today.
