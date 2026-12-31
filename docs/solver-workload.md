# What the solver is asked, and where its time goes

**Date:** October 2, 2026
**Status:** a measurement. The numbers that decided something are quoted in
[ADR-270](specification/adr/adr-270.md) D9; this file is the method and the
full tables behind them.
**Related:** [ADR-270](specification/adr/adr-270.md) (the solver's layers and
its determinism rule), [ADR-contracts-v1](specification/adr/adr-contracts-v1.md) D8-D9 (what
the prover asks)
**What ran:** `benches/solver-workload/` (the stress families, the analysis,
the fragment count and the run of z3 and cvc5), an instrumented copy of
`crates/nikaia-logic` at 0.0.368 (§1), and a query-dumping hook in
`crates/nikaia/src/prove.rs` that was never committed (§1); for §9,
`scripts/solver.nika fetch` and `compare` (2026-11-17)

**The conclusion, first:** the compiler asks tiny queries, almost all of them
bounds on single variables, and spends a few microseconds on each; what it
cannot answer today is one pattern, an equality with a coefficient. The
queries say how the fast paths must look and nothing about the core, which
SMT-LIB has to size.

---

## 1. The machine and the method

Intel Xeon @ 2.10 GHz, 4 vCPU, AVX2 and AVX-512 (F, BW, DQ, VL, IFMA, VBMI2,
VPOPCNTDQ) - a **shared virtual machine**. Rust 1.94 stable, `--release`.

* **The queries.** Every call of the reference solver in `prove.rs` wrote its
  query as SMT-LIB 2 (`smtlib::write`) to a directory, named by the answer the
  compiler got. Two sets:
  * **the recorded set**, 353 queries, dumped at 0.0.357 from `tests/prove.rs`,
    `tests/assert.rs` and the tests around them - the set every solver change
    since has been replayed against;
  * **the full suite**, 1 697 queries, dumped at 0.0.368 from
    `cargo test --release -p nikaia`.
* **The replay.** Each file is read back (`smtlib::read`) and answered
  in-process by a copy of `nikaia-logic` with counters: branches of the search,
  eliminations, combinations, the most bounds held at once, non-zeros of every
  derived bound, and the time inside Fourier-Motzkin. Each query is read,
  indexed and solved 20 times; the times are the mean of the 20. A *proved*
  answer's certificate is then checked 20 times.
* **The stress families** (`stress.py`): guards `x != k` for every `k` below a
  bound, unrelated `y != 0` beside a one-line proof, paths of `+1 or +2`
  steps, and `k` numbers that are each `-1` or `1` and sum to `1`.
* **z3 5.1.0 and cvc5 1.4.1** answer the same files through their Python APIs,
  a fresh solver per query (`others.py`). z3 also answered every dumped query
  once more to check the answers (§4).
* **The prover's share of a compile**: `nikaia lower` on `examples/calc` and
  `examples/inventory`, seven runs each, with the time inside `prove()`
  printed by a hook that was removed again.

## 2. The size of a query

| per query | recorded set (353) | | | | full suite (1 697) | | | |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| | median | p90 | p99 | max | median | p90 | p99 | max |
| variables | 1 | 2 | 3 | 4 | 1 | 3 | 3 | 4 |
| atoms `lin <= 0` | 2 | 8 | 10 | 12 | 2 | 5 | 8 | 12 |
| disjunctions | 0 | 1 | 3 | 3 | 0 | 1 | 2 | 3 |
| alternatives in all | 0 | 2 | 6 | 6 | 0 | 2 | 4 | 6 |
| branches searched | 1 | 3 | 5 | 5 | 1 | 2 | 3 | 5 |
| eliminations | 1 | 6 | 9 | 12 | 1 | 3 | 6 | 12 |
| bounds held at once | 2 | 3 | 3 | 3 | 2 | 4 | 4 | 4 |
| bounds derived | 1 | 5 | 6 | 8 | 1 | 3 | 6 | 8 |

* **Non-zeros per atom:** 1.01 (recorded), 1.05 (full suite); at most 1.67.
* **Density** of an atom, its non-zeros over the query's variables: median 1.00
  in both sets, because the median query has one variable. A derived bound has
  almost always eliminated every variable but the last: its density is 0.00 in
  the median and 0.02 on average over 978 derived bounds.
* **No query has more than four variables**, so every one of them fits an
  eight-lane dense kernel.

## 3. Which fragment

An atom is an **interval** atom (one variable), a **difference** atom (two
variables with coefficients `1` and `-1`) or **general**; a query falls in the
hardest fragment any of its atoms does. (Counted per comparison, so `x = y`
counts once.)

| | recorded set | full suite | stress set |
| :--- | ---: | ---: | ---: |
| interval only | 293 (83 %) | 1 153 (68 %) | 18 |
| interval or difference | 313 (89 %) | 1 413 (83 %) | 24 |
| general | 40 (11 %) | 284 (17 %) | 5 |
| coefficients of magnitude 1 | 790 | 3 593 | 892 |
| coefficients of magnitude 2 | 40 | 288 | 0 |
| larger coefficients | 0 | 0 | 0 |

## 4. What is answered, and what is missed

| | recorded set | full suite |
| :--- | ---: | ---: |
| proved | 179 | 649 |
| refuted (with a checked model) | 174 | 956 |
| unknown | 0 | **92** |

z3 agrees with every *proved* (unsat) and every *refuted* (sat) answer in both
sets. **The 92 unknown queries are four shapes**, all an equality with the
coefficient 2:

| times | the query, as asserted | z3 |
| ---: | :--- | :--- |
| 56 | `blank = 2·n`, `blank = 1` | unsat - **a proof missed** |
| 16 | `y = 2·x`, `y > 0` | sat |
| 14 | `four = 4`, `twice = 2·k`, `twice > 2` | sat |
| 6 | `d = 2·c`, `d < 0` | sat |

Fourier-Motzkin eliminates `n` over the rationals and keeps `blank = 1`, which
has a rational solution; the parity of `2·n` is lost with `n`. The satisfiable
ones fail at the model: back-substitution takes `y = 1` and then `x = 1/2`.
Eliminating an equality exactly - solving it for a variable with a unit
coefficient, or tightening by the gcd first - answers all 92; ADR-270 D8
makes them step 3's criterion.

## 5. Where the time goes

Sums over each set, in µs; *solve* includes reading the formula into atoms.

| | recorded set (353) | full suite (1 697) |
| :--- | ---: | ---: |
| SMT-LIB read (not on the compiler's path) | 743 | 3 328 |
| formula into atoms | 480 (26 % of solve) | 2 012 (28 %) |
| Fourier-Motzkin | 1 119 (60 %) | 4 113 (58 %) |
| the search around it | 265 (14 %) | 936 (13 %) |
| **solve, in all** | **1 864** | **7 060** |
| checking certificates | 458 (25 % of solve) | 1 218 (17 %) |
| solve per query, mean / median / max | 5.3 / 2.8 / 34.7 | 4.2 / 2.6 / 34.0 |

The slowest tenth of the queries takes a third (recorded) or 29 % (full
suite) of the time; the slowest are the queries with four variables, twelve
atoms and three disjunctions.

**Inside a compile:** `prove()` - frontend and solver together - took 0.07 ms
of `nikaia lower`'s 7.4 ms on `examples/calc` (1 %) and 0.63 ms of 10.2 ms on
`examples/inventory` (6 %), medians of seven runs. `nikaia lower` stops
before `rustc`, so the share of a build is smaller still.

**Repetition:** 30 of the 353 recorded queries are distinct once variables are
renamed in order of appearance (34 before renaming); 105 of the 1 697 (121).
The test suite compiles similar programs many times, so this is an upper
bound on what a result cache would hit in one project's build.

## 6. The stress families

| family | variables | atoms | disjunctions | branches | eliminations | solve, µs | z3, µs | cvc5, µs |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| guards, 32 | 1 | 68 | 33 | 67 | 67 | 500 | 2 596 | 3 800 |
| unrelated, 32 | 33 | 66 | 32 | 1 | 1 | 33 | 2 390 | 4 830 |
| `+1 or +2` path, 32 | 33 | 195 | 32 | 1 | 33 | 811 | 5 907 | 19 319 |
| parity, 8 | 8 | 34 | 8 | 251 | 2 008 | 15 526 | 3 050 | 9 398 |
| parity, 10 | 10 | 42 | 10 | 923 | 9 230 | 94 602 | 4 688 | 27 012 |
| parity, 12 | 12 | 50 | 12 | 1 025 (budget) | 12 288 | 159 909, unknown | 12 118 | 97 345 |

The z3 and cvc5 times include parsing and a fresh solver; z3 spends about
1 500 µs on a trivial query that way and 140 µs with one solver reused through
`push` and `pop`. On the compiler's queries the comparison is a comparison of
set-up costs; on parity it is a comparison of algorithms, and Fourier-Motzkin
loses by an order of magnitude at ten variables.

## 7. The size of a certificate

What [ADR-270](specification/adr/adr-270.md) D19's committed proof file would
hold, for the certificates of 0.0.368 (a split tree of refutations). *Bytes*
is a compact encoding estimated from the steps - one byte per step kind and
index, the multipliers as variable-length integers - before any text
encoding:

| | proved | steps: median | p90 | max | bytes: median | p90 | max | bytes in all |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| full suite | 649 | 3 | 6 | 6 | 10 | 22 | 22 | 7 073 |
| stress set | 22 | 35 | 455 | 9 702 | 122 | 1 643 | 34 648 | 46 379 |

The 649 proved queries of the suite are fewer than 105 distinct ones (§5), so
a project's file is a few kilobytes; the stress set's largest certificate is
parity with ten variables.

## 8. The solver's kernels, lowered from Nikaia

[ADR-270](specification/adr/adr-270.md) D8 step 1: three kernels a CDCL(T)
solver lives in, in `benches/solver-kernels.nika`, against the same
algorithms written by hand in Rust (`benches/solver-workload/kernels.rs`),
by `the_solver_kernels_lowered_against_rust_by_hand` in
`crates/nikaia/tests/measure.rs` - instructions retired under callgrind, both
halves printing the same checksums. Two further columns come from editing the
lowered Rust by hand, to find where the difference lives: every index helper
replaced by `as usize`, and only `index::at` replaced, `get` and `set` kept.

| kernel | Rust by hand | Nikaia, lowered | `as usize` everywhere | only `at` replaced |
| :--- | ---: | ---: | ---: | ---: |
| combining sparse rows, n = 200 000 | 1 018 M | 1 278 M (+25.5 %) | 1 053 M (+3.4 %) | 1 053 M (+3.4 %) |
| scanning watch lists, n = 2 000 | 10.8 M | 19.3 M (+79.6 %) | 12.6 M (+16.5 %) | 13.8 M (+28.2 %) |
| multiplying big integers, n = 20 000 | 724 M | 3 705 M (+411 %) | 1 132 M (+56 %) | 1 132 M (+56 %) |

**What the lowering has to change**, in the order of what it costs:

1. **`index::at` is the gap.** Every `xs[i]` with an `i64` index becomes
   `index::get(&xs, index::at(i))`, and `at` converts with a check for a
   negative index and a `#[track_caller]` panic path. `get` and `set` cost
   nothing; `at` costs the big-integer kernel a factor of 3.3 and the others
   most of their gap. A loop variable of `0..<n`, and a sum of such, is not
   negative - and where it is not obvious, the prover can show it
   ([ADR-contracts-v1](specification/adr/adr-contracts-v1.md)): an index known to be
   non-negative needs only the bounds check `Vec` already makes.
2. **What is left** (+56 % on big integers, +17 % on watch lists) is the
   index type: `i64` loop counters cast to `usize` at every access, where the
   Rust half counts in `usize` and lets the optimiser drop bounds checks; and
   `std` has no `Vec` of a given length (`vec![0; n]`), so the Nikaia half
   pushes zeros in a loop.

**Two programs that did not compile**, found on the way and worked around in
the benchmark so that it measures:

* **An index into a `mut` parameter.** `out[i] = x` where `out` is
  `mut out: Vec[u32]` is lowered as `index::set(&mut out, ...)` on what is
  already a `&mut Vec<u32>`; `rustc` refuses `&mut &mut Vec<u32>: Set`. The
  benchmark returns the vector instead.
* **A number its uses do not type.** `let variables = 2000`, used in a `u64`
  cast and as an index, is lowered as `let variables = 2000;` with no type,
  and `rustc` cannot infer what `watched[lit]` reads. The benchmark annotates
  it `i64`.

### 8.1 Closed, piece by piece (0.0.373)

Every piece of the gap above was traced to its cause and closed in the
lowering; one item of the list above was **misattributed**, and the table above
was taken against a `std` built without optimisation, which is not neutral
either. The corrections first:

* **The +56 % on big integers was not the `i64` counters.** It was `std`
  having no `Vec` of a given length: the Nikaia half grew its product by
  `push`, the Rust half allocated it with `vec![0; n]`. With `resize` in the
  ledger, and `let mut xs = []` followed by `xs.resize(n, v)` written as
  `vec![v; n]`, the kernel is at the Rust half's count.
* **The measurement linked an unoptimised `std`.** The tests find the test
  profile's `nikaia-std` beside themselves, at `opt-level = 0`, and `rustc`
  then uses that crate's unoptimised copies of generic code both crates
  instantiate - `RawVec<i64>::grow_one` among them - in place of its own: 88 M
  instructions on the sparse-row kernel that no build of a program pays. The
  measurement now builds `std` optimised, with the bitcode link-time
  optimisation reads, into a target directory of its own.

What the lowering changed, each found by reading the lowered Rust against the
hand-written one:

| piece | cost before | now |
| :--- | :--- | :--- |
| `index::at`'s sign test on every `xs[i]` | the gap of §8 | a counter that starts at a literal and only grows, and a range's binding, index `as usize`; a comparison with a length is made in `usize` |
| `count::of`'s `try_from` on a length | a branch per call | the same sign test, inlined |
| `Vec` of a given length | a `push` per element | `resize` in the ledger, fused into `vec![v; n]` |
| `&Vec<T>` parameters | a second load for every read | a list the body only reads is a `&[T]`, as text is a `&str` (ADR-text-representation-v2 D5) |
| a runtime started for a `main` that cannot pause | an I/O thread, so `malloc` takes locks | started on demand (`rt::on_demand`) |
| an index into a `mut` parameter; a number its uses do not type | did not compile | lowered (`&mut *out`; the range binding joins its bounds) |
| a literal no `i32` holds in a `Vec[u32]` | did not compile (`4294967295i64`) | the element's type |

**The numbers**, both halves against the same optimised `std`, from
`the_solver_kernels_lowered_against_rust_by_hand`:

| kernel | Rust by hand | Nikaia | Nikaia, `remove-bounds-checks:aggressive` |
| :--- | ---: | ---: | ---: |
| rows, `-O` | 993.3 M | 995.6 M (+0.2 %) | 998.1 M (+0.5 %) |
| rows, `-O`, `lto = fat` | 966.2 M | 959.0 M (−0.7 %) | 955.1 M (−1.2 %) |
| watch, `-O` | 10.56 M | 10.56 M (−0.0 %) | 10.45 M (−1.1 %) |
| watch, `-O`, `lto = fat` | 10.40 M | 10.33 M (−0.7 %) | 10.22 M (−1.8 %) |
| bignum, `-O` | 1 088.3 M | 1 087.9 M (−0.0 %) | 720.8 M (−33.8 %) |
| bignum, `-O`, `lto = fat` | 1 088.1 M | 1 087.6 M (−0.0 %) | 720.4 M (−33.8 %) |

**What is left, and where it lives:**

* **rows at `-O` without link-time optimisation, +0.2 %.** Not the
  lowering: the hand-written Rust with nothing changed but `use
  nikaia_std::prelude::*` at its top retires the same 1.76 M more. Linking
  `std` makes the program use `std`'s own copies of `RawVec<Vec<i64>>::grow_one`
  and `RawVecInner::finish_grow`, where alone it inlines its own; the
  remaining 0.6 M is code layout. Any link-time optimisation removes it -
  `lto = "thin"` gives 956.7 M against the Rust half's 966.2 M (−1.0 %) - and
  Part III 13.3 already names `lto = true` for throughput.
* **Overflow checks.** A Nikaia crate is built with them (Part III A.2), the
  Rust half here without. Measured with `-C overflow-checks=on` and fat LTO:
  rows 955.5 M (−1.1 % against the Rust half without), bignum 1 087.6 M
  (−0.0 %), and **watch 10.44 M, +0.7 %** - which §8.2 traces to one
  addition, `start + at`, not to `2 * v + 1` as first written. The same proof that drops an index check can
  drop an overflow check ([ADR-contracts-v1](specification/adr/adr-contracts-v1.md) §6's
  implicit checks); that is [ADR-prover-checks-v2](specification/adr/adr-prover-checks-v2.md)'s
  next step.
* **What `basic` buys here: nothing measurable.** Its one shape is the loop
  that LLVM already proves for itself. It exists for a check LLVM does not
  see through - a list behind a parameter, one inlined across a call - and as
  the level that asks no solver.

### 8.2 What a bound on a list's values would buy (0.0.378)

For [ADR-prover-checks-v2](specification/adr/adr-prover-checks-v2.md). **One correction to §8.1 first:**
the watch kernel's overflow cost is not `2 * v + 1` and `c * size`. Each check
was removed by hand from the lowered Rust (`<u32>::wrapping_*`) and counted
alone, with `-C overflow-checks=on` and fat LTO:

| the watch kernel, n = 2 000 | instructions |
| :--- | ---: |
| as lowered at `aggressive`, overflow checks off | 10.19 M |
| as lowered at `aggressive`, overflow checks on | 10.44 M |
| `2 * v` and `2 * v + 1` unchecked | 10.44 M (±0) |
| `checksum += 1`, `+= 3`, `+= 7` unchecked | 10.53 M (+0.8 %, layout) |
| `start + at` unchecked | 10.11 M (−3.2 %) |

LLVM already drops what the walk of ADR-prover-walk-v1 D1 can prove (`v < 2000`, so
`2 * v + 1` fits). The one check that costs reads `start` out of a list
(`let start = list[k]`, `list` one of `watched`), and nothing the walk keeps
says anything about a value read from memory. The same is true of two index
checks in the innermost loop, `value[blocks[k]]` and `value[arena[start +
at]]`: the position is a value out of a list.

**The upper bound of the gain**, by removing from the lowered Rust exactly the
checks that a bound on a list's values would prove, and nothing else - the
method of §8, against the same optimised `std`, fat LTO:

| | checks dropped | overflow checks on | overflow checks off |
| :--- | :--- | ---: | ---: |
| Rust by hand | - | 10.69 M | 10.37 M |
| Nikaia, `aggressive` | - | 10.44 M | 10.19 M |
| **with values' bounds** | `start + at`; `value[…]` at `blocks[k]` and at `arena[…]` | **9.68 M (−7.3 %)** | 9.76 M |
| **and a length from a filling loop** | the above; `arena[start + at]` | **9.41 M (−9.9 %)** | 9.44 M |

The values' bounds are `arena`'s, `< 2 * variables` (each is `… % (2 *
variables)`), which carries over to `blockers[*]`'s (each is one of
`arena`'s), and `watched[*]`'s, `<= (clauses - 1) * size` (each is `c * size`
with `c < clauses`). The second row also needs `arena.len() == clauses *
size`: one `push` per turn of `for _ in 0..<(clauses * size)`. Every variant
prints the same checksum.

**Sites, of the 40 of §8.1:** 22 proved today; values' bounds add 6
(`value[…]` twice, and `watched[first]`, `blockers[first]`, `watched[second]`,
`blockers[second]` at set-up); a filling loop's length adds 3
(`arena[start + at]`, `arena[c * size]`, `arena[c * size + 1]`). Of the 9
left, 5 need `x % n` (ADR-prover-walk-v1) and 4 need two lists known to be as long as
each other (`rv[i]` beside `rc[i]`, `blocks[k]` beside `list[k]`). rows and
bignum gain nothing from values' bounds: rows' arithmetic multiplies by a
parameter, bignum's `xi * y[j]` is a product of two unknowns, which no linear
fact bounds.

**What the walk costs today**, as the price a wider one starts from: `nikaia
lower --no-cache`, release build, wall clock over three runs.

| | `off` | `aggressive` |
| :--- | ---: | ---: |
| the 46 files of the repository that lower alone (8 024 lines) | 0.65 s | 0.66 s (+1 %) |
| `benches/solver-kernels.nika`, one lowering | 24 ms | 34 ms (+42 %) |

Wall clock on a shared machine, so the corpus row says "not measurable" and
the kernel row says "index-heavy code pays tens of milliseconds", no more.

### 8.3 Built (0.0.386)

ADR-prover-checks-v2 as built, measured as §8.2 was: both options at `aggressive`,
overflow checks on, fat LTO, against the same optimised `std`.

| | `off` | `aggressive` |
| :--- | ---: | ---: |
| rows, n = 200 000 | 948.5 M | 946.7 M |
| watch, n = 2 000 | 10.44 M | **9.41 M (−9.9 %)** |
| bignum, n = 20 000 | 720.4 M | 720.3 M |

The watch row is §8.2's upper bound exactly: every check it removed by hand
is proved - `start + at`, `value[blocks[k]]`, `value[arena[…]]`,
`arena[start + at]` - and 32 index sites are written without their check
(22 under ADR-prover-checks-v2 alone). All three print the same checksums at both levels.

**What it costs**, `nikaia lower --no-cache`, release build:

| | `off` | `aggressive` |
| :--- | ---: | ---: |
| the 46 standalone files, three runs | 0.65 - 0.71 s | 0.68 s |
| `benches/solver-kernels.nika`, one lowering | 24 ms | 40 ms |

Two changes brought the kernels there from a first build at 162 ms. A bound
was first found by searching for the least constant the solver proves -
about 30 queries a bound, 85 % of all queries; interval propagation finds the
candidate and the solver confirms each end with one query, proving the same
sites. And `emit::Needs::of`, which builds an emitter only to ask what a
program needs, proved every check a second time; it now builds it with both
options off.

**1BRC gains nothing**, as expected: `examples/1brc.nika` over a million
rows lowers to the same Rust at both levels. Its hot code is the grammar's
actions, which the walk does not enter, and `+=` in `Stats::add`, which keeps
its check (ADR-prover-checks-v2 D4). All its overflow checks together cost 1.4 %
(481.4 M against 474.6 M with `-C overflow-checks=off`).

### 8.4 What blocks an overflow proof in the corpus (0.0.393)

For [ADR-prover-stated-facts-v1](specification/adr/adr-prover-stated-facts-v1.md). Every `+`, `-` and `*` of one
whole-number type (`Checked::arithmetic`) in the 46 files that lower alone,
lowered at `remove-overflow-checks:aggressive` with a temporary print at each
site the walk tried: 129 sites, 23 proved. The other 106 were read one by one
and sorted by the fact the proof lacked; the counts are by hand, so
approximate:

| what the proof lacks | sites |
| :--- | ---: |
| a bound on values in a list of lists (`d[i - 1][j] + 1`) | ~28 |
| an upper bound on a length (`x.len() + 1`) | ~25 |
| a field of `self` (`self.at + 1`) | ~12 |
| a product or quotient of two unknowns (`i * i`) | ~12 |
| recursion, an unbounded parameter (`indent + 1`) | ~6 |
| a callee's result, a `char`'s range (`c as i32 - 48`) | few |

Grammar actions are not in the 129: the walk does not enter them. 1BRC's
`TENTHS` has three such sites; removing their checks by hand from the lowered
Rust, callgrind over a million rows of `benches/brc`'s generator: 481.3 M
instructions to 476.5 M, **4.8 a row (1.0 %)**. `examples/calc`'s actions
compute on numbers read from the input and can overflow; no proof applies.

### 8.5 Counted again, with `--bounds` (0.0.453)

`nikaia lower --bounds` (#389) over every `.nika` file of the repository that
lowers alone (`tests/errors` aside), at `aggressive`, counted rather than read
by hand. Before #383's length fact and #444's goal: 551 checks left standing.
After: **442**. Of 479 indexes, 207 are proved; of 290 operations, 120.

| what stopped the walk (`--bounds`) | sites |
| :--- | ---: |
| no fact bounds what it reads: a counter, a loop, a length, one list as long as another | 313 |
| a field (#384) | 96 |
| a list of lists (#385) | 25 |
| a product of two unknowns (#386) | 8 |

The first row is the report's catch-all. It holds #432's counters, #388's
paired lists and every value read from outside, and is not one fact.

### 8.6 What running a claim's call costs a build (ADR-359 D5, D7, D11-D13)

`nikaia lower --no-cache` and `nikaia lower-std`, release build (the
workspace's profile on both sides), instructions counted by callgrind, the
compiler before #632 step 1 (8506ecd) against the one with D5's folding, D7
and D11-D13 (ef12f50). Each binary lowers the same files; `lower-std` lowers
the same copy of `std`'s sources.

| | before | after |
| :--- | ---: | ---: |
| 26 files that lower alone (`benches/`, `examples/`) | 3 696.0 M | 3 710.5 M (+0.39 %) |
| `lower-std` | 679 084.7 M | 681 571.7 M (+0.37 %) |

No claim in these files needs a run, so this is the walk's own share: each
`let` and open claim looks for calls with known arguments. The largest single
file, `examples/n-body`, is +1.2 %.

### 8.7 Indexes read out of another list in `packages/logic` (#1890)

`nikaia check --bounds packages/logic/src/main.nika`, the binary of
b5dcd0ea0 (2026-12-05): 1393 indexes and operations, 710 proved. 186 stop
at *a value read out of a list, of which the walk knows no fact*: 125 an
element of a named list (ADR-prover-found-facts-v1 D1, D2), 46 another
read, 14 an element of a call's result, 1 a map's value. The 125 are sorted
here by the rule that would prove each one:

* **(a)** the elements of `Y` stay in `0..X.len()`, and the rule is
  inductive: 82 sites;
* **(b)** the same with `-1` allowed, read after a `>= 0` test: 12 sites;
* **(c)** a permutation pair `X[Y[v]] == v`, `Y[X[p]] == p`: 2 sites (and
  sv_sat.nika 960, `heap[i]` in `heap_up` with `i` from `place[v]` at 916,
  which shows under *no fact bounds what it reads*);
* **(d)** something else: 29 sites, kind named in the row.

Where `Y` lives is the gap D2 has to cross: **F** a field of the same
value as `X`; **P** a parameter against another parameter or `self`; **L** a
local; **I** an inner list (a list of lists, or the list field of an
element, D7); **E** a whole-number field of a list's elements (`item.n`,
`u.var`); **R** a call's result; **lin** the index is a linear term of the
element (`l / 2`, `l >> 1`, `c + 1`), so the end is D15's linear term.

| Sites (file:line) | Read | Kind | `Y` against `X` |
| :--- | :--- | :---: | :--- |
| sv_sat 951 | `place[heap[0]]` | a F | `heap` against `place`: pushes of `v < place.len()`, moves of its own elements |
| sv_sat 516, 521 | `seen`, `reason[trail[i] >> 1]` | a F lin | `trail` literals against `seen`, `reason` |
| sv_sat 827, 851 | `arena[c + 1]`, `c` in `learnts` | a F lin | clause offsets against `arena`, rebuilt by `compact` |
| sv_simplex 800, 802, 1112, 1175, 1192, 1712, 1774, 1790 (2), 1791, 1856 | `values`, `row_of`, `lower`, `upper`, `big_values[basic[r]]` | a F | `basic` against the per-variable lists |
| sv_simplex 2238, 2249, 2260, 2263, 2289, 2299, 2303, 2372, 2381, 2555, 2558, 2578, 2580 | `exam_at`, `col_rows`, `basic`, `atom_at`, `redo_in`, `touched`, `row_dirty`, `gcd_var_in`, `gcd_at`, `gcd_row_in` | a F / L | worklists (`dirty_list`, `touched_list`, `redo`, `gcd_vars`, `gcd_rows`, locals copied from them) against their flag lists |
| sv_walk 192, 387, 421 | `unsat_at[last]`, `clauses[c]`, `weight[f]` | a F | `unsat` against `unsat_at`, `clauses`, `weight` |
| sv_simplex 688 (2), 689 | `col_count`, `col_rows[c]`, `c` in `rows[r].cols` | a I | a row's columns against the column lists |
| sv_simplex 1731, 1815 (2), 1817, 1888 (2) | `big_values`, `upper`, `lower[v]`, `v` a row's column | a I | as above |
| sv_simplex 2252 (2), 2253 | `exam_at`, `rows[col_rows[v][k]]` | a I | inner lists of a field (the D7 gap for fields, `builder-facts`) |
| sv_cnf 584; sv_smt 527 | `truth`, `definition[l / 2]`, `l` in a clause | a I lin | clause literals against the per-variable lists |
| sv_elim 826 | `names[a.row.cols[i]]` | a I P | a parameter's rows against another parameter |
| sv_simplex 657, 1745 | `row_of[c]`, `c` in `row.cols` | a E P | a row handed in against `row_of` |
| sv_cnf 177 | `vars.names[c]`, `c` in `row.cols` | a E P | as above |
| sv_simplex 2354, 2357, 2359; 2786 | `bound_at`, `upper`, `lower[u.var]`; `var_form[t.var]` | a E | the `var` field of undo entries and terms |
| logic_lia 455; logic_search 93 (2) | `atoms[item.n]`; `ors[open_ors[i]]` | a E P | an element's field against the index's lists |
| logic_alethe 504 | `atoms[item.n]` | a E R | the same, of a call's result |
| logic_lia 823, 848, 916, 971; prover_arena 84; sv_fast 146 | `atoms[at]`, `held[place]`, `reads[part]`, `ids[u]` | a P | a parameter list of indexes against another parameter or `self` (a found precondition, D2) |
| sv_cnf 618; sv_elim 531, 546; sv_sat 530, 531; sv_simplex 1091 (2), 1092, 1700 | `values[free[at]]`, `head[own[at]]`, `head[opposite[i]]`, `unit`, `seen[v]`, `col_count`, `col_rows[came[m]]`, `rows[slot[r]]` | a L | a local list of indexes (D1) |
| sv_sat 544, 545; sv_trim 127 (3) | `seen`, `level[lits[i] >> 1]`; `atom_need[a]`, `[a + 1]`, `a + 1` | a L lin | a local's elements against a linear end |
| sv_check 212 | `value[l / 2]`, `l` in `touched` | a L lin | `touched` filled by `sv_unit_chain` through a `mut` parameter (D1: no bound) |
| sv_elim 884; sv_simplex 3053, 3700 | `inputs[l / 2]`, `l` in `c.lits` | a R lin | a conflict's literals against `inputs` |
| sv_elim 548, 576; 551, 552, 555 | `next[j]`; `held[j]`, `j >= 0` | b L | linked lists `head`/`next`, `-1` the end, against `next` and `held` |
| sv_simplex 659, 1750 | `rows`, `big_rows[row_of[c]]`, `at >= 0` | b F | `row_of`, `-1` for a non-basic variable, against the rows |
| sv_simplex 1510, 1513 (3), 1528 | `exam_at[r]`, `2 * r + 1`, `2 * r`, `rows[r]`, `r >= 0` | b F | as above |
| sv_simplex 2701 | `rows[row_of[b]]`, no `>= 0` test | c | `b` is basic: `basic[row_of[b]] == b` |
| sv_walk 191 | `unsat[unsat_at[c]]` | c | position map of a swap-remove list, `unsat[unsat_at[c]] == c` |
| sv_sat 330, 332, 439, 495, 499 | `watch_clause[a]`, `seen`, `level[q >> 1]` | d arena | a literal read at an offset of `arena`, which holds headers and literals in one list |
| sv_sat 840, 841 | `arena[c + 1]`, `wasted += arena[c] + 3` | d arena | an offset decoded from a sort key (`key % 2^32`) |
| logic_lia 722, 921, 923, 926 | `rank_names[form[at]]`, `present`, `ups`, `downs[rank]` | d stride | ranks at the even slots of a form, coefficients at the odd ones |
| sv_elim 316 | `place[c]`, `c` in `h.row.cols` | d cover | `place` grown to a computed maximum of the columns |
| sv_elim 349, 383 | `rows_of`, `product_over[place[c]]` | d cover | `place` starts at `-1` and every slot read was set before |
| sv_elim 102 | `uses[c]`, `c >= uses.len()` breaks | d range | `c = cols[i] as i64` of a `u32`: its lower end 0 is the type's range (D9), suspected not taken |
| sv_simplex 2273, 2295; sv_trim 240 | `atom_at[a]`, `a += 1`; `need[h]` | d field | a counter below another field (`old_atoms`, `made`), a relation of fields (ADR-contracts-v1), not an element rule |
| prover_arena 634; sv_pre 98 (2); sv_proof 609 (2), 675; sv_simplex 127, 453; sv_strategy 271; sv_walk 234, 421 | `p + base`, `l ± 1`, `k / d`, `k / scale`, `boolean += len`, `before + scratch[c]`, `weight[f] += 1` | d op | an operation on an element, not an index: overflow or division, under a parity fact (`l % 2`) for `l ± 1` |

The issue's sv_sat 967 and 971 (`heap[i]` in `heap_up`) are proved today; 960
stays checked under kind (c).

## 9. Against z3 and cvc5 on SMT-LIB (#1338)

This section is the record of the run below; the [performance page](https://nikaia-lang.org/research/performance/) shows the daily count on the 50-file sample. The prover research page summarises it; when it is measured again, check that the summary still holds.

**Ran on 2026-11-20** (0.0.1481, at 0e4862662), on the set `scripts/solver.nika
fetch` builds from GitHub at fixed commits (`tests/solver/SOURCES.md`): 578
QF_LIA and 519 QF_LRA files, each one query with a status and at most 1 MiB.
Ours is the rod (`sv_rod`, the CDCL(T) engine, `new`) built at
`opt-level = 3` (#2004; every figure before 2026-11-18 was one of a binary
built at opt-level 0, which cost about five times the instructions), z3
5.3.3, cvc5 1.4.2 (its static Linux release), each version as `--version`
printed it. The nightly oracle (`.github/workflows/z3.yml`) runs another z3,
4.15.4, pinned by its release asset; the comparison runs the z3 on this
machine's path. `compare --files target/smtlib/qflia` (and `qflra`), one
wall-clock limit of 10 s per file for all three, four cores, other agents'
builds running beside it part of the time: a file near the limit can fall on
either side of it, which is why time is ranked here and not quoted.

`compare` counts ours' unsolved files by reason itself (#2259): **overflow**,
a file that leaves `i64` (ADR-270 D11: answered `unknown` on purpose where a
simplex row does not fit `i64` even combined in double width and reduced by
its gcd, #2307), also where the walk after the overflowed search
ran on to the limit (the rod at the build-time case budget then answers
`unknown (overflow)`); **timeout**, past the limit otherwise; **unknown**,
any other reason. Ours ran under a case budget no limit reaches (#2090), so
no file stopped at the case budget, and no row is `unknown`.

No wrong answer and no disagreement, from any of the three, on 1097 files.

**Per family** (solved of the files; PAR-2 in seconds, an unsolved file 20 s;
*overflow* is ours' files that leave `i64`; *why* is what is left of ours'
unsolved files, each a timeout):

| family | files | ours | overflow | z3 | cvc5 | ours is | why |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- | :--- |
| QF_LIA 20180326-Bromberger | 1 | 1 | 0 | 1 | 1 | level | |
| QF_LIA 20220307-SMPT | 371 | 362 (0.8 s) | 0 | 367 (0.2 s) | 368 (0.2 s) | behind | 9 timeouts, 3 of them nobody solves |
| QF_LIA 20231117-c_inference | 31 | 30 (2.7 s) | 0 | 30 (2.0 s) | 12 (14.2 s) | level with z3, ahead of cvc5 | 1 timeout nobody solves (#2401: 3 solved) |
| QF_LIA CAV_2009_benchmarks | 1 | 1 | 0 | 1 | 1 | level | |
| QF_LIA bofill-scheduling | 2 | 2 (0.1 s) | 0 | 2 (0.0 s) | 2 (0.2 s) | level | |
| QF_LIA cut_lemmas | 1 | 0 | 1 | 1 | 0 | behind z3, level with cvc5 | |
| QF_LIA nec-smt | 3 | 1 (16.1 s) | 0 | 1 (14.6 s) | 0 | level with z3, ahead of cvc5 | 2 timeouts nobody solves |
| QF_LIA rings | 1 | 1 | 0 | 1 | 1 | level | |
| QF_LIA rings_preprocessed | 2 | 2 (1.2 s) | 0 | 2 (0.0 s) | 2 (3.5 s) | level | |
| QF_LIA seeds | 164 | 124 (4.9 s) | 36 | 162 (0.3 s) | 157 (1.2 s) | behind | 4 unknown z3 solves (#2307: 12 overflows fewer, 9 solved) |
| QF_LIA tightrhombus | 1 | 0 | 1 | 1 | 1 | behind | |
| QF_LRA 2017-Heizmann | 4 | 0 | 4 | 0 | 0 | level | |
| QF_LRA LassoRanker | 1 | 0 | 1 | 1 | 1 | behind | |
| QF_LRA clock_synchro | 4 | 3 (5.0 s) | 1 | 3 (5.0 s) | 3 | level | (#2400: 2 overflows fewer) |
| QF_LRA keymaera | 2 | 2 | 0 | 2 | 2 | level | |
| QF_LRA sal | 3 | 3 | 0 | 3 | 3 | level | |
| QF_LRA seeds | 499 | 499 | 0 | 499 | 499 | level | |
| QF_LRA spider_benchmarks | 2 | 2 | 0 | 2 | 2 | level | |
| QF_LRA tta_startup | 2 | 2 (1.0 s) | 0 | 2 (0.0 s) | 2 (0.1 s) | level | |
| QF_LRA uart | 2 | 1 (14.2 s) | 0 | 1 (11.0 s) | 1 (13.7 s) | level | 1 timeout nobody solves |
| **QF_LIA** | 578 | 524 | 38 | 569 (0.4 s) | 545 (1.4 s) | behind | 12 timeouts, 4 unknown |
| **QF_LRA** | 519 | 512 (0.2 s) | 6 | 513 (0.2 s) | 513 (0.2 s) | behind | 1 timeout |
| **QF_LIA**, 2026-12-15 (0.0.1778, ours only) | 578 | 553 (1.1 s) | 0 | | | | 23 timeouts, 2 unreadable |

Of the 54 QF_LIA files ours does not solve, 38 leave `i64`; of the 7 QF_LRA
files, 6. The c_inference row of ours was measured again on 2026-11-20 at
0.0.1504 (#2401, `compare target/smtlib/qflia`, ours only, no wrong answer):
since the simplex ranks a candidate entering variable by its column's size
times the rows it lies in (the size breaking ties), its column index, its
backtrack log and the pivot that reuses the rows it frees, 40_40_11_5_unsat
(9.7 s), 40_40_78_15_sat (7.2 s) and 50_50_45_6_sat (4.3 s) are answered,
where they ran 22, 15 and 16 s; the cases fell from 129697, 100283 and
37851 to 93218, 79331 and 20989. The pivot's row elimination is still
41 % of the instructions, so
40_40_11_5 lies near the limit. The QF_LIA row adds those three files to
0.0.1481's 521; the same run counted 519 in all, 4 SMPT and 1 nec-smt files
past the limit, each of which the rod before #2401 answers in the same cases
at 10 to 11 s on that machine: files at the limit, not lost.
The QF_LRA column of ours was measured again on 2026-11-20 at
0.0.1503 (#2400, `compare target/smtlib/qflra`, z3 only, no wrong answer, no
disagreement): clock_synchro's 3clocks and 8clocks `main_invar.base`, two of
the 8 overflows of 0.0.1481, are proved since #2307's double-width pivot;
the other families answered as before (z3 solved one Heizmann file at the
limit in that run). The 9clocks `main_invar.induct` file (z3 and cvc5 past
the limit too) still leaves `i64`: of the 28 distinct pivots that fail
there, 26 form rows whose entries do not fit `i64` even reduced by their gcd
(up to 72 bits; the first, on column 0, an entry of 15839712064400095872
with gcd 1); the two others fit reduced, but none of their entries fits
before the reduction, so no gcd is begun. A 128-bit gcd for those, and a
pivot on another violated row where every pivot of the lowest overflows,
were tried in #2400's run: both let the search go further, neither answers
the file. Since #2307 a simplex pivot whose row leaves `i64` is combined in
double width and reduced by its gcd: the seeds overflows fell from 48 to 36
(9 files solved, 4 now `unknown`); of the 36, 22 rows do not fit `i64`
reduced, and in 14 no entry fits, so no gcd is taken. Without them ours is
behind by the 12 QF_LIA timeouts, the 4 seeds `unknown` and the one
QF_LRA timeout, of which 7 neither z3 nor cvc5 solves within the limit
either: what is left to catch up on is 7 files, 6 of them SMPT. Level on
fourteen of the twenty families, ahead of cvc5 on c_inference (30 against 12)
and nec-smt, level with cvc5 on cut_lemmas. Against 2026-11-18 (0.0.1430),
ours solves 23 SMPT files more, one c_inference, two QF_LIA seeds, one
rings_preprocessed, both tta_startup and one uart file; no family lost a
file. The overflow rows are the files that leave `i64`: counted, not hidden,
and not a defect. Every timeout ours has where another solver answers is an
issue of its own (the solver lane).

**QF_LIA again, 2026-12-15** (0.0.1778, develop at e3c82e2d2 plus #3894's
"the simplex searches its branch-and-bound splits on a stack of frames",
`compare --timeout 10 --files target/smtlib/qflia`, ours only, no z3 or
cvc5 on this machine): 553 of 578 solved, no wrong answer, **no file
`unknown (overflow)`** (38 on 2026-11-20; the BigInt resume of #2707,
#2749, #3437 and #2307 carries them since), 23 timeouts and 2 nec-smt
files unreadable. Per family: SMPT 365 (6 timeouts), c_inference 30 (1),
cut_lemmas 0 (1), nec-smt 1 (2 unreadable), rings_preprocessed 2, seeds
149 (15 timeouts: sat-unbd-sage 1, 8, 10, 11, 12, 14, 16, 19, 20, 22 and
five unsat-cut_lemma files), tightrhombus 1, the others as before. Each
exit answering `LgUnknown::Overflow` traced (a tagged copy of
`packages/logic` on the 25 unsolved files): none ends a file; the only one
reached is `conflict`'s `i64` lemma (`sv_sx_lemma`) in cut_lemma_03_012
and sat-unbd-sage14, resumed in BigInt. The same run on develop alone
solved the same 553, but the rod died of a stack overflow on eight
sat-unbd-sage files at compare's case budget (the simplex's
branch-and-bound nested a call per split), which `compare` scored
`unknown`; they now search to the limit. `run --summary --timeout 10`
(the build-time case budget) checked every answer it gave: 192
certificates, 325 models, no wrong answer.

**QF_LIA against z3 and cvc5 again, 2026-12-20** (#3901; 0.0.1796,
`packages/logic` at 18ca8b448, the rod built by the solver lane's pinned
compiler of 011d800b; `CVC5=... compare --timeout 10 --record F --files
target/smtlib/qflia`; z3 5.5.0 and cvc5 1.2.1 as `--version` printed them,
both other builds than the run of 2026-11-20; other agents' builds beside
it): 581 files (the 578 and the three of `vik`), no wrong answer, no
disagreement, no file `unknown (overflow)`. PAR-2 per file, an unsolved file
20 s:

| family | files | ours | z3 | cvc5 | ours is | why |
| :--- | ---: | ---: | ---: | ---: | :--- | :--- |
| QF_LIA 20220307-SMPT | 371 | 367 (0.3 s) | 367 (0.2 s) | 369 (0.2 s) | level with z3 in files, behind in time | 4 timeouts: `RwMutex-PT-r0010w0500` RC and RF, which z3 and cvc5 solve in 1 to 9 s, and the two `SharedMemory-PT-000050`, which nobody solves |
| QF_LIA 20231117-c_inference | 31 | 30 (2.5 s) | 30 (1.9 s) | 12 (14.3 s) | level with z3, ahead of cvc5 | 1 timeout nobody solves |
| QF_LIA cut_lemmas | 1 | 1 (2.8 s) | 1 (0.5 s) | 0 | level with z3, ahead of cvc5 | |
| QF_LIA nec-smt | 3 | 1 (15.7 s) | 1 (14.7 s) | 0 | level with z3, ahead of cvc5 | 2 `unknown` (memory, 2.5 GiB) nobody solves |
| QF_LIA rings_preprocessed | 2 | 2 (0.7 s) | 2 (0.0 s) | 2 (2.9 s) | level | |
| QF_LIA seeds | 164 | 164 (0.0 s) | 163 (0.2 s) | 157 (1.1 s) | ahead | |
| QF_LIA, the other 9 families | 9 | 9 | 9 | 9 | level | |
| **QF_LIA** | 581 | 574 (0.4 s) | 573 (0.4 s) | 549 (1.3 s) | ahead of both in files | 5 timeouts, 2 unknown |

The wall time summed over a family, a timeout counted at the limit: SMPT
ours 108 s, z3 63 s, cvc5 55 s; seeds ours 11 s, z3 29 s, cvc5 120 s. So
seeds is no longer behind: its five slowest files of ours are `cut_lemma`
files (0.6 to 1.8 s, z3 0.04 to 0.9 s). Where SMPT is behind, the time sits
in a few large files: `BART-PT-040-RC-00` 8.4 s against z3's 0.6 s,
`BART-PT-030-RF-00` 4.9 against 0.4, `Referendum-PT-1000-RC-00` 2.9 against
0.4.

**Where the instructions went, 2026-12-20** (#3901 item 2; the five slowest
solved files of ours in each family, the rod of the run above under
`valgrind --tool=callgrind`, `new:cases=1099511627776` as `compare` runs it,
`callgrind_annotate --inclusive=yes`):

* **SMPT** (`BART-PT-040-RC-00` 98.0 G, `RwMutex-PT-r0010w1000-RF-00` 85.5 G,
  `BART-PT-030-RF-00` 67.5 G, `Referendum-PT-1000-RC-00` 37.0 G,
  `RwMutex-PT-r0010w1000-RC-00` 29.3 G; 317 G in all): the equality
  elimination `sv_eliminate` is 78 % (from 52 % on Referendum to 94 % on
  `RwMutex-...-RC-00`, which the pre-pass answers alone), `sv_substitute`
  inside it 14 %, and the copies of its growing `i64` lists
  (`task_block::list::grown`, then `memcpy`) 14 %. It solves one equality a
  round and rebuilds the bucket table of every row each round: a trace
  counted 4096 rounds, its cap, over 16445 rows on `BART-PT-030-RF-00` and
  over 37142 on `RwMutex-...-RF-00`, and 3003 over 11007 on Referendum. It
  also runs more than once on the same rows: on `BART-PT-030-RF-00` twice in
  `sv_pre` (two `sv_smt_search_cnf` calls of the strategy, the same rows,
  each about 20.2 G) and once more in the Fourier-Motzkin theory's `check`
  (16441 rows, 20.2 G), so about a third of the family's instructions is an
  elimination done again. The simplex is 6 %, `lg_contradictory_at` 6 %,
  the proof check 3 % (12 % on `RwMutex-...-RF-00`), reading the file at
  most 6 % (Referendum; under 2 % on the others).
* **seeds** (`unsat-cut_lemma_02_005` 11.1 G, `unsat-cut_lemma_01_002`
  8.8 G, `unsat-cut_lemma_02_008` 6.6 G, `sat-problem__006` 3.9 G,
  `unsat-cut_lemma_02_013` 3.3 G; 33.7 G in all): the simplex's `feasible`
  91 %, its `pivot` 58 % (52 to 56 % of each `cut_lemma` file its own code,
  the rational arithmetic `sv_rat_mul`, `sv_rat_add` 13 % more), reached
  through the branch-and-bound and cut search of one theory check: `run
  --stats` counts one theory conflict and no decision on the `cut_lemma`
  files, and 187592 to 295536 cases. On `sat-problem__006` the BigInt
  resume (`big_enter`, `sv_big_combine`) is 42 %.

**Memory.** The median peak is ours 18 MiB, z3 34 MiB, cvc5 18 MiB (QF_LIA),
ours 16, z3 31, cvc5 16 MiB (QF_LRA); the runner itself already holds 15 MiB,
the floor below which no child reads (§ *Against another solver* in
`docs/measuring.md`), so ours and cvc5 are at most that on most files. The
largest peaks: ours 4533 MiB (`Referendum-PT-0500-RF-00`, a timeout; 2538 MiB
on 2026-11-18), z3 259 MiB and cvc5 1177 MiB (both on SMPT `RwMutex`).

**Instructions** (`compare --instructions --files tests/solver/sample`, the
50-file CI sample, callgrind, run at a6d5844dd, whose `packages/logic` and
`scripts/solver.nika` are those of 0e4862662; the same answers as above, with
the limit and the CLIs' own limits a hundred times wider). Ours leaves 3
sample files unsolved, all overflow; z3 and cvc5 solve all 50. Over the 47
files all three solve:

| sample family | files | ours, median | z3, median | cvc5, median | ours, total | z3, total | cvc5, total |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| QF_LIA 20180326-Bromberger | 1 | 34.4 M | 38.7 M | 370.0 M | 34 M | 39 M | 370 M |
| QF_LIA 20220307-SMPT | 16 | 8.7 M | 20.4 M | 32.4 M | 322 M | 376 M | 761 M |
| QF_LIA seeds | 6 | 11.7 M | 24.4 M | 55.1 M | 101 M | 536 M | 768 M |
| QF_LRA seeds | 24 | 1.4 M | 8.7 M | 17.6 M | 52 M | 217 M | 468 M |
| all | 47 | 3.2 M | 14.0 M | 18.9 M | 509 M | 1 167 M | 2 367 M |

Ours now costs fewer instructions than z3 on every sample family, in median
and in total: 44 % of z3's total over the 47 files and 22 % of cvc5's, its
median a quarter of z3's. On 2026-11-18 (0.0.1430) ours' totals were
Bromberger 92 M, SMPT 767 M, QF_LIA seeds 116 M, QF_LRA seeds 59 M, all
1 034 M, behind z3 on Bromberger and SMPT; both are ahead now. The single
file furthest behind is still SMPT `Diffusion2D-PT-D10N150-RF-00`, 123 M
against z3's 55 M (2.3 times; six times then).

**Where SMPT's instructions went** (2026-11-18, 0.0.1430, measured again
on 2026-12-20 on other files, above: the 16 sample files, then 767 M, callgrind at opt-level 3): 56 % was
allocation (libc's `malloc`, `free` and their internals, and the
`task_block::Place` allocator), charged to the first solver function up the
call graph: `sv_eliminate` 236 M (31 % of the total), `sv_substituted` 56 M
(7 %), `sv_smtlib_script` 30 M (4 %), `sv_row_sum` 22 M (3 %), `sv_smt_run`
17 M (2 %). `sv_eliminate`'s own code was the largest own cost after that
(9 % on `Diffusion2D-PT-D05N100`).

**Wall time, beside** (the sum over the set, a run cut at the 10 s limit):
QF_LIA ours 845 s, z3 183 s, cvc5 512 s; QF_LRA ours 24 s, z3 69 s, cvc5
80 s. Ours runs each file it does not solve to the limit (its case budget
does not end it first, #2090), so its QF_LIA sum is mostly its 66 unsolved
files; it ranks as the solved count does on QF_LIA.

**QF_UF and QF_UFLIA, 2026-12-20** (0.0.1796 plus the EUF lane, #3895's "the
solver reads and answers uninterpreted functions (EUF) by an e-graph",
`compare --timeout 10 --files target/smtlib/qfuf` (and `qfuflia`), against
z3 5.5.0 only, no cvc5 on this machine). The sets are those `fetch` builds
since this lane (`tests/solver/SOURCES.md`): 24 QF_UF and 25 QF_UFLIA
files, every one `unsat`, so the run checks certificates and no model (the
models of the package's tests are verified, `sv_uf_terms_hold`). No wrong
answer, no `unknown`, no disagreement; ours answers every file, z3 too.

| family | files | ours | overflow | z3 | cvc5 | ours is | why |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- | :--- |
| QF_UF 2018-Goel-hwbench | 3 | 3 (0.2 s) | 0 | 3 (0.1 s) | | level | |
| QF_UF NEQ | 1 | 1 (0.2 s) | 0 | 1 (0.0 s) | | level | |
| QF_UF QG-classification | 20 | 20 (1.5 s) | 0 | 20 (0.1 s) | | level | |
| QF_UFLIA TwoSquares | 3 | 3 (0.0 s) | 0 | 3 (0.0 s) | | level | |
| QF_UFLIA mathsat | 18 | 18 (0.7 s) | 0 | 18 (0.0 s) | | level | |
| QF_UFLIA wisas | 4 | 4 (0.2 s) | 0 | 4 (0.0 s) | | level | |
| **QF_UF** and **QF_UFLIA** | 49 | 49 (0.9 s) | 0 | 49 (0.0 s) | | level | |

Level in the count, behind in time: the slowest file, QG-classification
`qg5-gensys_icl588`, takes 8.9 s against z3's 0.5 s, and mathsat
`EufLaArithmetic-hard-hard20` 6.1 s against 0.07 s (its D4 rounds, each a
new search with the interface equalities found so far). The peak is ours
108 MiB at most (hard20), z3 35 MiB.

**QF_AX and QF_ALIA, 2026-12-20** (0.0.1796 plus the EUF lane, #3897's "the
solver decides arrays (select, store) by read-over-write and extensionality
lemmas", `compare --timeout 10 --files target/smtlib/qfax` (and `qfalia`),
against z3 5.5.0 only, no cvc5 on this machine). The sets are those `fetch`
builds (`tests/solver/SOURCES.md`): 346 QF_AX files (z3test seeds and the
smtlib-2023 storecomm and swap families) and 31 QF_ALIA files. A `sat`
answer comes with a model the runner verifies, the array terms included
(`sv_array_holds`); an `unsat` one with a certificate in which each
read-over-write and extensionality instance is derived as ADR-solver-euf-v1
D6 says. No wrong answer, no `unknown`, no disagreement.

| family | files | ours | overflow | z3 | cvc5 | ours is | why |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- | :--- |
| QF_AX storecomm | 46 | 46 (0.0 s) | 0 | 46 (0.0 s) | | level | |
| QF_AX storeinv | 38 | 38 (0.2 s) | 0 | 38 (0.0 s) | | level | |
| QF_AX swap | 261 | 261 (0.3 s) | 0 | 261 (0.0 s) | | level | |
| QF_AX read5 | 1 | 1 (0.0 s) | 0 | 1 (0.0 s) | | level | |
| QF_ALIA ios | 24 | 24 (0.0 s) | 0 | 24 (0.0 s) | | level | |
| QF_ALIA piVC | 5 | 5 (0.0 s) | 0 | 5 (0.0 s) | | level | |
| QF_ALIA read2, stack | 2 | 2 (0.1 s) | 0 | 2 (0.0 s) | | level | |
| **QF_AX** | 346 | 346 (0.2 s) | 0 | 346 (0.0 s) | | level | |
| **QF_ALIA** | 31 | 31 (0.0 s) | 0 | 31 (0.0 s) | | level | |

The QF_AX rows are of the run after #4387's "the proof check replays the
other steps of a QF_AX swap certificate in what the step names, so the last
two files finish" (the same command, ours only, z3's column from the first
run). Every file answers inside the limit; the slowest are the `unsat` swap
files (the arrays proved equal after a chain of swaps), whose time is in the
check of the certificate, which replays each congruence clause against the
closure of its negated equalities (ADR-solver-euf-v1 D7), not in the search.
The lemma rounds are still each a new search; what was slow was the check,
which builds the closure once and undoes each clause's merges in a hashed
table, and the making of the lemmas, which finds a `select` by a map instead
of a walk over every application: `unsat-swap_t1_np_nf_ai_00005_005` went
from 50 s to 1.0 s, `sat-swap_invalid_t1_np_sf_ai_00008_005` from past the
limit to 6.2 s. Since #4367 the index keeps the last clause's negated
equalities on a stack, takes off what the next clause does not name and
closes only what it adds. Since #4387 a clause stops at the first added
equality after which one of its equalities holds, adds first those it took
off last, so the stack stays near the next clause's, and a merge appends the
pending applications to one queue instead of returning a vector per join;
the e-graph of the search keys its signatures by numbers, not strings.
`unsat-swap_t1_np_nf_ai_00009_006` went from 11.5 s (before #4367) to 2.0 s,
`00010_001` from about 16 s to 7.8 s, `00010_009` from near the limit to
6.6 s. Ours is
right on every file it answers. The peak is
ours 158 MiB (a swap file), z3 35 MiB.

**QF_BV, 2026-12-21** (0.0.1797 plus the bit-vector lane at `queue/bv`
7b23372b, #3898's "the solver decides bit-vectors (QF_BV) by bit-blasting",
`compare --timeout 60 --files target/smtlib/qfbv/mul` (and `plain`), against
z3 5.5.0 only, no cvc5 on this machine; "The solver's QF_BV answers are
compared with z3 and cvc5 on SMT-LIB", #4254). The sets are those `fetch`
builds (`tests/solver/SOURCES.md`): 285 files, the 74 that hold a `bvmul`
apart in `mul/` (all from vik's sample of SMT-LIB's QF_BV library), the 211
others in `plain/` (25 p4dfa and 20 grsbits of the 2023 submission, 166 of
vik's sample; four of vik's are copies of p4dfa and grsbits files). The
limit is 60 s per file, since a bit-blasted file is rarely answered in 10.
No wrong answer and no disagreement on any of the
285 files.

| family | files | ours | overflow | z3 | cvc5 | ours is | why |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- | :--- |
| QF_BV mul (vik) | 74 | 45 (47.9 s) | 5 | 60 (24.4 s) | | behind | multipliers, gate bound, memory |
| QF_BV p4dfa | 25 | 2 (110.6 s) | 0 | 8 (84.3 s) | | behind | search |
| QF_BV grsbits | 20 | 0 (120.0 s) | 0 | 3 (107.6 s) | | behind | search |
| QF_BV plain (vik) | 166 | 144 (16.7 s) | 0 | 154 (9.4 s) | | behind | memory, nesting |
| **QF_BV plain** | 211 | 146 (37.6 s) | 0 | 165 (27.6 s) | | behind | |
| **QF_BV** | 285 | 191 (40.3 s) | 5 | 225 (26.8 s) | | behind | |

Ours answers one file z3 does not (Sydr `jasper__predicate_93`, `unsat` in
3.9 s; z3 at the limit). The 35 files z3 answers and ours does not, by cause:

* **Multipliers** (mul, 9): wienand-cav2008 `commute08`, `commute16`,
  `distrib08` (z3 `unsat` in 13 ms by rewriting; ours blasts the products and
  searches to the limit), Sage2 `bench_3488`, `4088`, `12044`, `16332`,
  VS3 `A6`, Sydr `jasper__predicate_82`. These wait for "Multipliers are
  proved as polynomials, not bit-blasted: an algebraic engine with polynomial
  proof steps" (#4449).
* **The gate bound** (mul, 5 `unknown (overflow)` after 6-196 ms): three
  files multiply by a constant, which the reader charges as a full
  multiplier and so stops at `bv_spend`'s 1 000 000 gates ("The bit-vector
  reader charges a constant multiplier as a full one and stops at the gate
  bound", #4484); `brummayerbiere4/unconstrained07` and `10` are `sat` because
  their terms are unconstrained, which z3 eliminates before it blasts (12 ms);
  that elimination is not decided yet.
* **Memory in the reader** (7): tcas45 times out at 4.68 GB and tcas60 is
  stopped at 4.13 GB, both 8 KB, z3 `unsat` in 13 ms; in plain, pspace
  `ndist.b` ×4 (z3 `sat` in 2-3 s) and log-slicing `bvadd_12887` (z3 `unsat`
  in 15 s). They belong to 14 files of under 2 KB with bit-vectors 12 000 to
  27 984 bits wide (also pspace `ndist.a` ×7, `shift1add.24955` and
  `bvadd_12000`, which z3 does not answer either), all stopped at
  12.9-13.9 GB within 7-11 s, where z3 stays under 643 MiB. The arena keeps
  every node's variable list, which grows as nodes × variables: at width
  1 000, 2 000 and 4 000 `ndist.b` peaks at 188 MB, 684 MB and 2.65 GB
  ("Reading a bit-vector circuit keeps every node's variable list: 4 GB for
  an 8 KB file", #4485).
* **Nesting** (plain, 1): rubik `6moves_mti_5-Atd_00004_bmc` is
  `unknown (unreadable)` after 628 ms; one assertion nests 3 035 `let`s, over
  the reader's limit of 1 200; z3 `unsat` in 94 ms ("The reader refuses let
  chains nested deeper than 1 200", #4490).
* **Search** (plain, 13): p4dfa 6 and one vik copy (z3 `sat` in 1-32 s),
  grsbits `grs-32-16`, `64-16`, `96-16` (z3 `unsat` in 17-56 s) and two vik
  copies, `mcm__42` (z3 `unsat` in 25 s). The circuits
  are read and the search runs to the limit; it is the CDCL core's speed on
  large circuits, not a gap of the bit-vector layer. Of the files both
  answer, ours is slowest on spear `cvs_vc81761` (40 s against z3's 0.6 s)
  and `uum8` (37 s against 4.9 s).

The peak is ours 4 571 MiB in mul (tcas45) and 13 596 MiB in plain (the wide
files above), with medians of 206 MiB and 18 MiB; z3's is 221 MiB and
639 MiB, medians 54 MiB and 53 MiB.

## 10. What this does not measure

* **The whole of SMT-LIB.** Its release is on Zenodo, which the container
  this ran in could not reach; §9 runs the 1097 files of the GitHub
  submissions and mirrors it could, and every other statement about SMT-LIB in
  ADR-270 is from the literature and marked so.
* **Threads.** Everything ran on one thread.
* **The frontend's own cost** beyond the `prove()` total of §5.
