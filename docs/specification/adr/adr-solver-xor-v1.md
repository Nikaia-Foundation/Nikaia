# ADR-solver-xor-v1: XOR constraints are a type of their own, propagated by Gauss-Jordan elimination during the search and checked by three proof steps

**Status:** Accepted
**Date:** December 18, 2026 (owner's requirements of the same day for CNF/XOR
workloads of 15 000 to 75 000 variables and 64 000 to 330 000 clauses; the
solver-special session)
**Answers:** how the SAT core takes XOR constraints natively, from its API and
from a DIMACS dialect, and propagates large XOR-linear subsystems that unit
propagation cannot invert, with every answer still checked
**Supersedes / Related:** [ADR-270](adr-270.md) D5 (one proof log, replayed
without search), D12 and D16 (the SAT core's search and log); 
[ADR-solver-reformulation-v1](adr-solver-reformulation-v1.md) §6 (a new step
kind of the proof log is its own decision)

## 1. Question

Does an XOR constraint reach the SAT core as clauses (its CNF expansion, with
cut variables for long ones) or as a constraint of its own, and if of its own,
how does the search reason with it and how does the proof log certify that
reasoning?

Without an answer the core cannot take the cryptographic and coding-theory
workloads the owner named: an XOR of `k` literals expands into `2^(k-1)`
clauses, and a system of XORs is solved by Gaussian elimination in polynomial
time while resolution, and so CDCL over the clauses, needs exponential proofs
for it (Tseitin formulas, Urquhart 1987).

## 2. How others do it

| solver | its answer | what it costs there | source |
| :--- | :--- | :--- | :--- |
| CryptoMiniSat 5 | XORs recovered from or given as `x` lines, Gauss-Jordan elimination over GF(2) during the search with two watched columns per row, lazy reason clauses, matrices per cluster of XORs, switched off where they do not pay | BDD-based FRAT proofs only in recent versions; elimination proof by external tools | Soos, Gocht, Meel, CAV 2020 ("Tinted, detached, and lazy CNF-XOR solving"); Han and Jiang, CAV 2012 |
| Bosphorus, xnf tools | Gaussian elimination as preprocessing only (ANF, XL) | no consequence the search finds later is used | Choo, Soos, Chai, Meel, ICCAD 2019 |
| Kissat, CaDiCaL | XORs extracted from clauses for preprocessing (`xor` gates in elimination) | no native constraint, no Gauss during the search | Biere et al., SAT competition reports 2020-2024 |
| pseudo-Boolean / BDD proof systems (VeriPB, FRAT-XOR) | XOR reasoning certified by parity steps or BDDs | a checker beyond clauses | Gocht and Nordström, AAAI 2021 |

What does not transfer: CryptoMiniSat's proofs do not cover the matrix
reasoning in our sense of ADR-270 D5 (a small checker that replays each step
without search). We must certify each implication.

## 3. Options, weighed

* **A. CNF expansion.** The reader expands each `x` line into clauses. Nothing
  new in the core or the checker; exponential in the XOR length and blind to
  linear combinations.
* **B. Native XORs, elimination only at level zero.** Gaussian elimination once
  before the search, its consequences as clauses. Misses every combination
  that becomes unit only under the search's assignments.
* **C. Native XORs, Gauss-Jordan elimination during the search, three proof
  steps.** XORs are their own entries of the log; each clause the search
  derives from them is checked by summing the XORs it names.

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent | if it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | the XOR workload pays exponentially | - | yes | yes | the workload stays out of reach |
| **B** | partly | yes | yes | yes | half the gain; the search still walks the XOR space |
| **C** | yes: a query without XORs runs the clause propagation alone, one length test | yes | yes | yes: each step is checked like a learned clause | the checker refuses the step and the answer is `wrong`, never trusted |

On a Trivium-like generator (288 state bits, three AND terms and four XORs per
keystream bit, 18 of 32 state bits known; 74 988 variables, 112 212 clauses,
49 800 XORs) option C answers in 7 484 conflicts and 10.4 s where the same core
without elimination needs 76 286 conflicts and 26.6 s.

## 4. Decision

Option C.

### D1 — An XOR is a constraint of the query, over atoms, never expanded.

`SvQuery.xors` holds `SvXor { vars, odd }`: the atoms ascending, each once, and
whether an odd number of them is true. `sv_xor_of_lits` folds negated literals
into the parity and cancels an atom named twice. The DIMACS dialect is
CryptoMiniSat's: `x1 -2 3 0` says the XOR of the literals is true, so the
reader (`sv_dimacs_read`) and the API (`sv_sat_xor_of`) give the same XOR.

### D2 — Three proof steps; the checker sums XORs over GF(2).

* `XorInput(k)`: XOR `k` of the query, an entry.
* `XorSum(ids)`: the sum of earlier XOR entries, an entry.
* `XorClause(lits, ids)`: a clause, accepted where every atom of the sum of the
  XOR entries `ids` is named by a literal of `lits` and the one assignment that
  makes every literal false gives the sum the other parity.

The empty clause from an XOR that sums to `0 = 1` is an `XorClause` with no
literals. A checked clause is an ordinary entry, so `Learn` resolves on it as
on any other. The checker's cost is linear in the sizes of the XORs named.

### D3 — Gauss-Jordan elimination over GF(2) during the search, complete for each matrix.

The XORs are split into the components of the variables they share, and a
component of more than `max_rows` XORs (300 by default) into blocks of that
many, taken in the order of a breadth-first walk over shared variables that
starts at an end of the component (the last XOR a first walk from its first
XOR reaches, as in Cuthill-McKee): neighbouring XORs land in one block
whatever the order of the input, and a chain is cut into pieces of itself.
Blocks cut only where they share few variables: when the variables of the
blocks, each counted once per block, exceed the component's by more than half
of them (an expander, as random XORs couple), the component stays one matrix,
as long as its rows times its columns plus rows stay within 2^34 bits (2
GiB). A chain's blocks share about a fifth of its variables (Trivium-like
instances of 2 000 to 75 000 variables: 0.18 to 0.22), random XORs of three
over 12 000 variables 1.35; cut into blocks of 300 none of six such instances
was solved in the measured runs (2026-12-18), kept whole each was in 5 to 20 s.
Such a component is still cut into blocks at the start and built as one
matrix only at the first restart, at level zero, beside its blocks (their rows
stay: redundant, but every reason they gave stays valid; the new matrix takes
the assignment of level zero into its masks and checks every row). A query the
clauses all but decide ends before that: random 3-SAT over 12 000 atoms with
XORs of three at a ratio of 0.2 XORs a clause was answered on the blocks after
one conflict, in 0.11 s and 23 550 row additions, where the whole matrix took
5.2 s and 5.2 million row additions to imply nothing; at 0.05 the answer came
in 12.6 s instead of 16.0 s, and the systems of D5 with no clauses or few lost
0.2-0.4 s for the hundred conflicts before the first restart (2026-12-19, the
measuring rod).
The bound was 2^30 bits (128 MiB) until 2026-12-19. Generated CNF-XOR
instances of n atoms, 0.96 n random XORs of three and 0.56 n clauses of three
crossed it at about 15 000 atoms: cs15000 was answered in 4 s, cs30000 and
cs45000, whose expander was then cut into blocks, passed 280 s. With 2^34 bits
cs30000 was answered in 46 s and c75x (75 000 atoms, 72 000 XORs, 42 000
clauses) in 596 s, where the blocks passed 900 s; its matrix of 130 389 rows
took about 1.2 GiB and nearly all of the time went into its elimination at
the first restart, with eight pivots a pass (below).
Each block is a matrix of bit rows in reduced row echelon form, built once at level zero. Each row has two triggers, its
basic column and a watched one, open while the row has two open columns; when
a basic column is assigned and another column of the row is open, the basis
moves there (the row is added to every other row holding that column). Then a
combination of the matrix's rows with one open column is a single row, so the
matrix implies every literal and finds every conflict that its XORs imply
under the assignment (Han and Jiang 2012). `max_rows = 0` keeps every XOR as a
plain row with two watched variables.

A matrix of 256 rows or more is brought into that form 32 pivots at a
time (the method of the four Russians): the 32 pivot rows are reduced
against each other, and the sums of each eight of them, 256 per group, are
tabled over the columns they span; every other row adds in one pass the four
sums its pivot columns select, so one row addition does the work of up to 32
and the row is read and written once for them. With one table of eight the
random systems of D5 (12 000 atoms, kept whole) fell from 18.1 to 6.3 million
row additions and from 5.3-5.6 s to 2.9-3.1 s; a matrix too large for the
cache is limited by memory traffic, which four tables cut by four once more:
cs30000 fell from 32.3 to 9.8 million row additions and from 46 s to 26 s,
c75x from 195 to 57 million and from 596 s to 353 s (2026-12-19, the measuring rod, same answers
and conflicts).

### D4 — Explanations feed the conflict analysis as clauses, written lazily.

A row that implies a literal above level zero is that literal's reason as it
stands. A row is not changed while it is full, so its clause is written into
the arena and the log only when the conflict analysis resolves on the literal.
A conflict writes its clause at once. Each matrix row keeps the set of inputs
it was combined from, so its clause names one `XorSum` of them, cached until
the row changes. The clauses are dropped at the next reduction, or at a restart
once more than `keep_reasons` collected.

### D5 — XORs that the clauses spell out are gathered, by a fourth proof step.

A CNF file often encodes an XOR of `k` atoms as the `2^(k-1)` clauses over
exactly those atoms that forbid every assignment of the other parity. Before
the search (`sv_sat_xor_with`), the clauses of at most `gather` atoms (5 by
default, `0` switches it off) are grouped by their set of atoms; a group that
holds all `2^(k-1)` clauses of one parity becomes an XOR of the query, beside
the `x` lines. A clause of the group may be missing where a shorter clause over
some of its atoms subsumes it (a simplifier strengthens a 3-clause to a binary,
say): the shortest such clause covers each assignment of the other parity that
the full clauses leave open. A group or parity with fewer than half its clauses
present is not tried. The clauses stay: the search keeps them, the matrix adds the
linear reasoning over them.

* `XorGather(vars, odd, ids)` (text form `G{vars}/{0|1}/{ids}`): an XOR entry,
  accepted where `vars` has 1 to 20 atoms, ascending, each once; `ids` names
  earlier clause entries, each over some of the atoms of `vars` and no other,
  each atom once; each forbids at least one assignment of the other parity
  that no earlier clause of `ids` forbids; and together they forbid all
  `2^(k-1)` assignments of the other parity. A clause over `j` of the `k`
  atoms forbids the `2^(k-j)` assignments that extend its falsifying one. Then
  the XOR follows from the clauses.

The checker counts what each clause forbids; it stops past `8 · 2^(k-1)`
assignments, so its cost per step stays `2^(k-1)` times a small factor, bounded
by the limit of 20 atoms.

Measured on random XOR systems spelled as CNF (12 000 atoms, 12 000 XORs of 3
atoms, every row in one matrix, opt-level 3): with 5 % of the clauses
strengthened to a binary, D5 without subsumed clauses gathers too few XORs and
the search does not end in 200 s; with them it gathers 11 595 and answers in
24 s. The unsatisfiable variant (12 000 gathered) is refuted at level 0 in
7.6 s, nearly all of it the setup elimination; with the tabled elimination of
D3 in 2.9 s.

### D6 — Variables no clause names are taken out by concatenating their XORs.

A CNF-XOR file often cuts a long XOR into short ones joined by fresh variables
(`a ⊕ b ⊕ t = 0`, `t ⊕ c ⊕ d = 1`); a fresh variable is named by no clause. After
the gather of D5, `sv_sat_xor_tuned(query, max_rows, gather, concat)` takes such
variables out before the search, while `concat > 0`:

* A variable no clause names that is in exactly one live XOR: the XOR is
  dropped. Whatever the other variables hold, it can be satisfied by that
  variable.
* One in exactly two live XORs: both are replaced by their sum (the symmetric
  difference of their variables, the parities added), provided the sum has at
  most `concat` variables. The sum is logged as an `XorSum` of the two entries,
  so the refutation stays checkable without a new rule.
* An empty odd sum is kept, so that the setup refutes it.

The eliminated variables leave the decision heap. On a model, `xor_extend`
sets them in the reverse order of their elimination, each so that its recorded
XOR holds. The order is sound: the other variables of a recorded XOR are either
never eliminated or eliminated later, so they are set when the variable is; and
of two XORs replaced by their sum, the sum holds and the first is made to hold,
so the second does. `xor_extend` writes the values without trail entries; it
runs once, on the final model of a one-shot solve.

The limit is the rod's `concat` (12 by default); the APIs that existed before
(`sv_sat_xor_of`, `sv_sat_xor_with`, `sv_dimacs_line_with`) keep 0, so their
matrices see the query as written. Measured with the rod on random XOR systems
of 3-variable pieces cut from longer XORs, beside random 3-clauses (conflicts;
`concat=0` against `concat=12`, the counts the same for 6 and 24): 120
variables 54 701 against 395 (312 eliminated), 180 variables 606 774 against
5 567 (56.7 s against 0.25 s), 240 variables 86 510 against 48 973 (68 s
against 3.5 s). On XORs of 10 cut into pieces, the limit matters: 1 802
conflicts without, 3 329 at 4, 170 at 8 and 964 from 12 up (980 eliminated);
the unsatisfiable variant takes 101, 102, 4 985 and 2 (1 127 eliminated). 12
is the smallest limit that took out every cut variable on these. Instances
without free variables are unchanged (nothing eliminated).

### D7 — The CDCL(T) engine gathers the XORs its encoding writes.

SMT-LIB `xor` and `=` over formulas reach the encoding of `sv_cnf.nika` as
`(p ∧ q) ∨ (¬p ∧ ¬q)` (a chain of `xor` nests it, each level over the one
before). The encoding writes such a disjunction over two literals of distinct
atoms as one definition atom `d` and the four clauses that forbid the
assignments of `d, p, q` with an even number true: the XOR `d ⊕ p ⊕ q = 1`,
in place of a definition for each conjunction and a third over them.
Constants, one atom twice and every other shape keep the old encoding.

The two encodings propagate the same: each assignment of two of `p`, `q`,
`(p ⇔ q)` forces the third in both. They differ in the number and the order
of the atoms, and with it the order of the search. On the regression set
(2026-12-19), with no XOR propagating, spider_benchmarks-current_frame
went from 714 to 959 in theory work; the rings instance went from 1086 to
1038 and sal-carpark from 209 to 207. The work is the same with the gather
switched off. Narrowing the encoding to the links of an XOR chain (both sides
atoms, or one side such a link) left spider at 959 and lost 45 of its 81 XORs.
So the rule stays as it is: the difference is the order of the search, not
a cost of the encoding.

Before the search, `sv_smt_search_cnf` runs the gather of D5 (groups of at
most 5 atoms) over the encoded clauses and hands what it finds to the matrix
of D3, logged as `XorGather` of the clause entries, so a refutation of the
engine stays checkable with the rules of D2 and D5. The clauses stay; the
theory sees only arithmetic atoms, and the definition atoms are Boolean. The
engine does not restart, so blocks would never get their whole matrix: it
keeps a component of up to 4 096 XORs as one matrix (`sv_smt_xor_rows`, 4
MiB at most), and a larger one that D3 keeps whole is built at once
(`xor_build_later`), not at a first restart. The masks of every matrix take
what is assigned when it is built, since the units of the encoding come
first. The statistics line names the
XORs and their propagations and conflicts where there are any, so the outputs
of queries without XORs do not change.

This is the route for bit-vector theories too: a bit-blasted `bvxor` or an
adder writes the same shape, and an encoding that knows its XORs can hand
them over in `SvQuery.xors` without the gather.

Measured on two XORs over the same `n` Booleans in two orders, with two
arithmetic atoms the Booleans imply (`sv_smt_test_chains`; 2026-12-19, the
measuring rod, engine `new`). Of opposite parities: `n` = 40 proved in 0.008
s (3 conflicts, 25 decisions, 4 of the conflicts found by the matrix), 200 in
0.02 s, 1 000 in 0.19 s. Cut into blocks of 300, the pairs of 200 and 1 000
(397 and 1 997 XORs) ended at the case budget (1 024) with no conflict of the
matrix, as the blocks share the variables the permutation spreads. Of the same
parity: the models of 200 and 1 000 in 0.03 and 0.22 s.

The models were what took long: the check of a model walked the term DAG of
the query as a tree, and a chain of `xor` names each level twice, so
`TermArena::variables`, the Boolean values of `lg_verify_model` and
`sv_real_truth` took 2^n steps (1.1 s at `n` = 22, 4.5 s at 24, over 60 s from
28, with 20 decisions of the search). Each walk now visits a shared term once.

The theory of Fourier-Motzkin (engine `new-fm`) took 14 s on the pairs of
200 where the simplex took 0.02 s: its propagation after each partial check
recomputed the bound of every asserted literal once per atom, a sum of rows
each time, which grows as `n`^3 with the decisions an XOR chain makes. It
now reads the asserted bounds once per call: 1.0 s at 200, the same answers.

## 5. Consequences

* The SAT core takes CNF-XOR input from the API, from DIMACS with `x` lines and
  from the measuring rod (`xor[:rows=N,budget=N,gather=N,concat=N]`), recovers the
  short XORs a plain CNF spells out as clauses and joins XORs cut by
  variables no clause names. Each answer is checked: a
  model on every clause and XOR, a refutation by `sv_check`.
* The checker grows by four rules and one entry kind (an XOR); it stays under
  ADR-270 D5's 1 500 lines.
* The log grows by one `XorClause` per explanation used and one `XorSum` per
  changed row used. The cost is accepted: it buys the certificate.
* A query without XORs pays one length test per propagation call.
* A dense matrix is never switched off (decided 2026-12-19). A rule tried
  on 2026-12-18 turned a matrix into plain rows at the next restart when
  fewer than 1 in 100 of at least 20 000 checks found an implication or a
  conflict. It cost the most where it struck: on a 1 200-row instance the
  conflicts rose from 1 690 to 47 912 (1.4 s to 29.9 s), and it saved
  nothing measurable elsewhere. A matrix that rarely implies can still be
  the one that implies what matters. Against plain rows (`xor:rows=0`) on
  the measuring set the matrix lost only where it implied nothing:
  `p_0.2`, 0.14 s against 0.09 s (23 550 row additions, no implication).
  It won on every instance whose XORs carry the answer: `r_120` took
  0.02 s against 7.4 s, `t100` 1.6 s against 19.3 s, and `r_180`,
  `r_240`, `t500`-`t1500`, `k10`, `k10u`, `p_0`, `pu_0` and `pu_0.05`
  took 0.01-3.4 s where plain rows passed their 120-300 s limit. The
  worst loss is a fraction of a second; the gains are orders of magnitude.

## 6. What this does not decide

* Faster elimination of matrices far beyond the cache. c75x still spends
  nearly all of its 353 s eliminating its whole matrix once, limited by
  memory traffic; blocking the columns for the cache, or rows the lowering
  can vectorize, is not decided. The generated instance s75, whose clauses
  are random 3-SAT at a ratio of 5.17, passed 900 s, but its clauses, not its
  XORs, made it hard.

* Recovering XORs cut by variables that clauses also name (D6 joins only
  those no clause names), and XORs a CNF spells out beyond D5's groups and
  their subsumed clauses.
* Native XORs from the bit-vector encoding (D7 gathers them from its
  clauses; handing them over directly waits for the bit-blasting of ADR-270
  D13).
