# ADR-prover-checks-v2: An Index or Overflow Check a Proof Shows Unneeded Is Removed — `[build] checks` (`proven-bounds-checks`, `proven-overflow-checks`) and What a Removed Check Lowers To

**Status:** Accepted
**Date:** December 12, 2026
**Answers:** [ADR-contracts-v1](adr-contracts-v1.md) §6's open question for two of the checks
nobody writes - *whether a proved check is not emitted* - for an index out of
bounds and for an arithmetic overflow: who decides it, what a removed check
lowers to, and what the build defaults to
**Supersedes / Related:** how the facts are walked is
[ADR-prover-walk-v1](adr-prover-walk-v1.md), the facts the compiler finds
about data are [ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md), and
what a build refuses is [ADR-prover-refusals-v1](adr-prover-refusals-v1.md) ·
[ADR-contracts-v1](adr-contracts-v1.md) D3 (a claim the compiler proves has no check emitted, and means the same either way), D9-D10 (what the prover reads),
[ADR-270](adr-270.md) D1 (Fourier-Motzkin in the logic layer) and D5 (a check is removed only on a certificate its checker accepts),
[ADR-285](adr-285.md) D1 (an index is an `i64`) and D5 (an overflow stops the program at every build),
[ADR-218](adr-218.md) D1 (every `unsafe` topic is a small crate of its own),
[ADR-258](adr-258.md) (the four weights),
[ADR-348](adr-348.md) (`skip-free-at-exit`, the one word `optimization` keeps),
Part III A.2 (an index out of bounds, an overflow and a conversion that does not fit stop the program at every build) and 13.3 (`[build]`)

## 1. Question

`xs[i]` stops the program where `i` is outside `xs`, and `a + b` stops it
where the sum leaves its type (Part III A.2). Each check is a compare and a
branch, nothing alone; in a loop it is what keeps the code generator from
unrolling and vectorising. In the big-integer kernel of
`benches/solver-kernels.nika` the index checks in `out[i + j]` are 34 % of
the instructions.

The checks are not optional: reading past a list's end or overflowing is a
defect, and the stop is how it is seen. But a check that **cannot fail** is a
cost, not a check. ADR-contracts-v1 D3 drops a written `assert` the prover proves; the
same question stands for the checks nobody wrote.

**May the compiler remove an index or an overflow check, when, who decides
it, and what does a removed check lower to?** What a list holds, which
makes most of the costly checks provable, is
[ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md)'s question.

## 2. How others do it

| Language / tool | Its answer | Who writes the bound | Source |
| :--- | :--- | :--- | :--- |
| **Rust** | always checked; LLVM removes what it proves from the code it sees; `get_unchecked` in `unsafe` for the rest | - | the language, from memory |
| **Swift** | checked; `-Ounchecked` removes the checks *without proof*, so a wrong index is undefined behaviour | - | from memory, not checked |
| **HotSpot C1, .NET RyuJIT** | range-check elimination from induction variables, conditions, lengths and a type's own range; **never** from what an array holds | - | `c1_RangeCheckElimination.cpp`, RyuJIT `rangecheck.cpp` |
| **Ada / SPARK** | range subtypes, also as component types; checked at each store, or GNATprove proves the absence of run-time errors | the programmer | [GNATprove output](https://github.com/AdaCore/spark2014/blob/master/docs/ug/en/source/how_to_view_gnatprove_output.rst) |
| **Wuffs** | refinement types, also as element types (`array[4096] base.u16[..= 4095]`); every index and overflow proved at compile time, by interval arithmetic and earlier `if`s; what is not proved is refused | the programmer, in the type | [bounds-checking note](https://github.com/google/wuffs/blob/main/doc/note/bounds-checking.md) |
| **Pascal** | subrange types; with `{$R+}` stores are checked at run time | the programmer | [range and overflow checks](https://github.com/modern-pascal/modern-pascal-introduction/wiki/What-are-range-and-overflow-checks-(and-errors)-in-Pascal) |
| **Liquid Haskell, Dafny** | refinements in type arguments (`[{v:Int \| v < n}]`), quantified invariants or subset types; an index is a proof obligation | the programmer, partly inferred | [ICFP'14 paper](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/07/LiquidHaskell_ICFP14.pdf), [Dafny types](https://github.com/dafny-lang/dafny/blob/master/docs/DafnyRef/Types.md) |
| **Astrée** | *array smashing*: an array is one abstract cell, an interval every write joins | inferred | snippet only, the paper was not reachable |
| **Clousot** (FunArray) | an array split into segments with symbolic bounds, one interval each | inferred | [Cousot, Cousot, Logozzo, POPL 2011](https://www.microsoft.com/en-us/research/wp-content/uploads/2011/01/POPL090-Cousot-Cousot-Logozzo.pdf) |
| **LLVM `!range`** | metadata on a load; rustc sets it for `bool`, `char`, enum tags, `NonZero` | the frontend, as an **assumption** | rustc's `builder.rs` |
| **Rust pattern types, Zig** ranged integers | exist only inside the compiler (Rust) or as an open proposal (Zig) | would be the programmer | [rust#123646](https://github.com/rust-lang/rust/issues/123646), [zig#3806](https://github.com/ziglang/zig/issues/3806) |

**What transfers.** SPARK's and Dafny's order - **prove, then drop** - and
the JIT's range-check elimination for the loop shape that is most of the
cost. For what a list holds, two families: the programmer writes a bound in
the element type (Wuffs, Ada, Liquid Haskell, Dafny), or the tool infers one
interval per array from every write (Astrée, Clousot). Both put the work at
the write, which runs less often than the read.

**What does not.** Swift's `-Ounchecked` and LLVM's `!range` used as a guess:
a build option that turns a stop into undefined behaviour changes what a
program means, and Part I 1.2 lets no build option do that. Wuffs refuses
what it cannot prove; Nikaia checks it, so a proof not found costs speed,
never a refusal. Astrée's and Clousot's precision comes from a fixpoint over
loops; the walk here is a single forward pass that forgets at a loop's head.

## 3. Options, weighed

| | What it is | ADR-258 D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **A** leave it to LLVM | every check emitted | yes | no: the author rewrites the loop until LLVM sees it | no: the checks LLVM does not see stay | yes | slow, never wrong |
| **B** an unchecked mode | `-Ounchecked`, or `!range` assumed | yes | yes | yes | **no**: a flag changes meaning | memory read past the end, silently |
| **C** remove what is proved, with no setting | ADR-contracts-v1 D3's rule as it stands for an `assert` | yes | yes | yes | yes | a wrong proof, everywhere, and no build that shows it |
| **D** remove what is proved, and a setting that keeps it | `checks = "proven-bounds-checks:keep"`; values' bounds inferred from every write | yes | **yes**: nothing is written | yes: `remove` is the default | yes: meaning never changes | a wrong proof, caught by the certificate's checker before a check is removed; at `keep` a wrong proof names itself (D14); a bound not found costs speed only |
| **E** the bound written in the element type | `Vec[Vec[u32 in 0..<32000]]` (illustration only), checked or proved at each write | yes | no: the author writes and keeps ranges | yes | **no**: a range type for list elements alone, which the language has nowhere else | a new place for the program to stop |

**D is chosen.** B changes what a program means. C removes the checks as D
does, but leaves no build in which a wrong proof is seen: D's `keep` is that
build (D14). A leaves the work to the developer. E reaches what D cannot - a
bound across a call, a list behind a parameter - but is a new kind of type,
and ADR-258 D2 says the compiler works first.

The number that decided it: on the solver's watch kernel the index proof
alone gives 10.44 M instructions against 10.69 M for Rust by hand, and 9.41 M
with the bound on a list's values.

## 4. Decision

### D1 — One setting, `checks`, of `NAME:LEVEL` words.

`checks = "NAME:LEVEL,..."` in `[build]`, or `--checks=NAME:LEVEL` on the
command line, for every command that lowers (`lower`, `build`, `run`, `test`).
Words are comma-separated, and the command line may give the flag more than
once; a later word for a name wins, and the flag wins over the manifest. The
first name is `proven-bounds-checks`: an index the compiler proved inside its
list. The levels are `remove` (the default, D11) and `keep`. A name or a level
the compiler does not know stops the build before anything is read, naming
the words there are.

Unlike Part I 1.2's options it changes nothing a program means (D2), so a
single build may override it, as it may `--target`. It is part of the build's
cache key, and reaches the wrapper Cargo runs as the other options do
(`NIKAIA_CHECKS`).

### D2 — No level removes a check that is not proved.

An index check is removed only where `0 <= i < xs.len()` holds **every time**
the index is reached. The program means the same at every level: where the
proof holds, the check could not have stopped it; where it does not, the
check stays. A level says what is written, not what the program may do, and a
program that stops at an index at `keep` stops at it at `remove`. The same
holds for every name of D1's setting.

### D3 — The loop over a list's own length is proved without the solver.

`xs[k]` where `k` is the binding of an enclosing `for k in lo..<xs.len()`,
`lo` is a literal that is not negative or the binding of such a loop, and
nothing in the loop's body can change `xs`'s length or `k`: `xs` is not
assigned or bound again, not handed to a call, not captured by a lambda, and
every method called on it is one a fixed list knows to keep the length
(`len`, `contains`, `iter`, `sort`, `swap`, …). An index inside a lambda in
the loop is not proved: the lambda may run after the loop. No solver is
asked; the pass is linear in the body, and runs at every build beside
[ADR-prover-walk-v1](adr-prover-walk-v1.md) D1's solver.

### D4 — A removed index check lowers to `proven::read` and `proven::write`.

The checker records which indexes are a position into a `Vec` or an `Array`
(not a range, not a map's key); the emitter writes a proved one of those as

```rust
*unsafe { nikaia_std::proven::read(&xs, (i) as usize) }
unsafe { nikaia_std::proven::write(&mut xs, (i) as usize, value) }
```

`proven` is `crates/unsafe/proven-index` (ADR-218 D1): three functions over
`get_unchecked`, each with a debug assertion, its README listing every
`unsafe` and its argument, checked by `scripts/check-unsafe-crates.sh` like
the others. `nikaia-std` re-exports it and stays `#![forbid(unsafe_code)]`.
The `unsafe` the emitted code writes stands on the proof, which is the
argument; the crate holds the one operation the proof licenses.

### D5 — A compound assignment is the read, the operation and the write it means.

`xs[i] += d` on a list of numbers (or of `bool`s) at a position [ADR-prover-walk-v1](adr-prover-walk-v1.md) D1 or [ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D1
proves is lowered as the value, then the position, then one `proven::read`,
the operation and one `proven::write` - the element read once, as `+=` reads
it. A slot that is not a copy, such as text, keeps its checked index, because
reading it out would move it. `x += d` on a name of one whole-number type is
recorded by the statement's first byte and proved as `x + d` with what is
known of `x` before the statement; a proved one lowers as D10 lowers `x + d`
([#387](https://github.com/Nikaia-Foundation/Nikaia/issues/387)).

### D6 — `proven-overflow-checks`, the second name of D1's setting.

`proven-overflow-checks:remove` writes a `+`, `-` or `*` of one whole-number
type without its overflow check where the walk proved the result stays inside
that type, a negation where it proved the operand is not the type's least
value, and a shift where it proved the amount is below the type's width
([ADR-prover-walk-v1](adr-prover-walk-v1.md) D6). The name is independent of
`proven-bounds-checks`, with the same levels and default, and part of the
cache key like it. D2 holds: an overflow check that is not proved stays.

### D8 — Both levels are held to the same output and the same stop.

Every program the tests run prints the same at `remove` and at `keep`, and a
program that stops at an index or an overflow at one stops at the same one at
the other, with the language's message - never with `proven-index`'s debug
assertion. At `keep` a proved check that fails stops with a message that names
the proof (D14); it appears only where a proof was wrong, so a program whose
proofs hold prints the same at both. The tests that hold a level to this are
compiled without `-O`, so that a wrong proof stops there instead of reading
past the end. A lowering is kept only where, on the solver's kernels, it is at
or below the one at `keep` with LTO.

### D9 — How hard the compiler proves and what happens to a proof are two settings.

**`proving`** says how hard the compiler proves: a level that maps to a step
budget for the solver (ADR-270), counting only its expensive steps - a case,
an elimination - which costs less than reading a clock and answers the same
everywhere. It reaches both clients: the claims a program writes (ADR-contracts-v1)
and the checks it does not write, index and overflow. **`checks`** says only
what happens to a check that was proved: `remove` writes it without its
check, `keep` keeps it.

**Why two.** One switch for both would mean *search harder* and *remove what
was found* at once. A program that wants more of its defects found at build
time would have to take the removed checks with it, and a program that wants
neither would have no budget to set. The two buy different things: more
proving buys **safety**, because more defects are found before the program
runs ([ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D1); removing checks
buys **speed**, at a risk proving alone does not carry (D11).

**Why changing one does not redo the other.** The proofs depend on `proving`
and the sources; `checks` only chooses what is written. A build that switches
`checks` proves nothing again and caches nothing twice.

### D10 — A removed overflow check lowers to `proven::add`, `sub` and `mul`.

A proved `+`, `-` or `*` lowers to `unsafe { nikaia_std::proven::add::<T>(a,
b) }` (`sub`, `mul`), from `proven-index`, as a proved index lowers to
`proven::read`: `<T>::unchecked_add` behind a `debug_assert` of
`checked_add`. `T` stays named, which ties the proof's type to the emitted
one: if they ever disagreed, `rustc` would refuse the program instead of
computing something else. The operation tells the optimiser that it does not
overflow, which `wrapping_add` does not: in 1BRC's `fast.nika` that saves one
instruction a row at `x86-64-v3`, where `wrapping_add` loses what the check it
replaces told the optimiser. A wrong proof stops at the assertion in every
build that keeps debug assertions, D8's tests among them, and is undefined
behaviour in one that does not, as a wrong proved index is and a proved shift
is ([ADR-prover-walk-v1](adr-prover-walk-v1.md) D6).

**Rejected:** `<T>::wrapping_add` (`_sub`, `_mul`), which needs no `unsafe`.
It turns a wrong proof into a wrong number rather than undefined behaviour,
but the index and the shift beside it do not, so the operation would be the
one place that paid for a guarantee the program as a whole does not have, and
it costs the instruction above. `<T>::unchecked_add` written into the program
directly: the same code, but an `unsafe` outside the listed crates (ADR-218)
and no assertion in a debug build.

### D11 — A proved check is removed by default: `proven-bounds-checks` and `proven-overflow-checks` are `remove` unless the build says `keep`.

* A program's build reads `proven-bounds-checks` and `proven-overflow-checks`
  as `remove` where neither the project's `checks` nor `--checks` names them.
* The guarantee of ADR-378 D1 (no `unsafe` but the program's own) holds for a
  build that says both `keep`; at `remove` a proved index is written as
  `proven::read` and a proved operation as `proven::add`, `sub` or `mul`
  (D4, D10).
* The default is part of the cache key as the level itself: a build that
  names `remove` and one that names nothing share their cache.

**Why `remove`.** The checks a proof shows unneeded are what keeps the code
generator from unrolling and vectorising a loop (§1), and the program means
the same either way (D2). The risk is a wrong proof: a proof is checked by its
certificate (ADR-270 D5), but the certificate covers the solver's arithmetic,
not whether the query the walk built says what the program does. A wrong walk
is a defect of the compiler, as a wrong lowering is, and at `remove` it turns
a defect of the program that would have stopped cleanly into undefined
behaviour. What carries that risk: no check that is not proved is removed
(D2); a removed one is still asserted in a build that keeps debug assertions
(D10); and `keep` is the build that tests the proofs, where a wrong one names
itself (D14).

**Rejected:** `remove` only in a release build. A check a proof removes is
removed in both; a debug build differs only in asserting it (D10), so one
default for both keeps the two builds proving the same thing.

**A check that is its loop's only exit with a constant count stays**
(supervisor, 2026-12-20, #4355). In `while a < b` (or `<=`) whose body steps
`a` up and `b` down by constants, the condition gives the loop no constant
count. The first read `xs[a]` of an `Array` of a written length, among the
statements every turn runs, is then the one exit that has one, and the code
generator fully unrolls the loop on it: proved away, it does not. The walk
does not hand that read out as proved (`loop_exit_checks`), and the report
names it as kept for that. Measured on fannkuch_bytes at x86-64 (n 10): the
read kept and the others of the loop proved, 170.2 instructions a
permutation; all proved, 218.7; HEAD before #4342, 181.5.
`assert_unchecked` of the bound at the read, or an exit `if a >= N { break
}` in its place, gives no constant count and measured as all proved (#4349).

**A short copy loop runs over its list's whole width** (supervisor,
2026-12-20, #4386). A proof that drops a check may not make the program
slower. In `for i in a..<b` (or `a..=b`) whose body writes `xs[i] = xs[i ±
c]` within one `Array` of `N` items, `N` at most 64, the write and the read
proved, the loop has no exit but its count once the checks are gone, and the
code generator turns it into a call of the C library's `memmove`, which
costs more than the copy of so few items. The loop is written `for i in
a..N - c` (`a..N` for `i - c`), its end `b` taken once before it and the
turns from `b` on skipped at the top of the body: the proofs bound `b` by
`N - c` wherever a turn runs, so the same turns run, and a skipped store is
no copy the code generator can make a call of. Keeping the read's check
does not help: the code generator proves it away itself and makes the call
anyway. Measured on fannkuch_bytes at x86-64 (n 10) with the block's exit
`r >= n - 1`, which proves the rotation's reads: written `0..=r`, 204.7
instructions a permutation, 104.4 million of them in `memmove`; the read
kept, 204.8; the whole width, 171.9 with no `memmove`, as much as the exit
`r == n - 1`, which leaves the reads checked.

### D12 — `std` and the toolchain are lowered with the D11 default.

The toolchain's own lowering does not follow an option of the program it
serves (Part III 13.2): `std` is lowered at the default, both `remove`,
whatever the program names. The number that decided it, from `lower-std
--bounds`: 2543 of 4058 indexes and 1394 of 2490 operations are proved, in
227 of the 294 lowered files.

### D13 — An append the walk proves within the list's capacity lowers without its growth path: `proven::push` and `proven::extend`.

A `push` or `extend` asks whether the list has room and grows it where it has
not: a check nobody writes, like an index's, and removed the same way (D11).
The bounds walk knows a list's **capacity** beside its length: at least `n`
after `Vec(capacity: n)` (Rust may give more; at least is what is known), at
least the length always, unchanged by `truncate` and `clear`, and grown only
by a growth the walk cannot rule out. An append of `k` items where the walk
proves `len + k <= capacity` is written as

```rust
unsafe { nikaia_std::proven::push(&mut xs, value) }
unsafe { nikaia_std::proven::extend(&mut xs, &items) }
```

with a debug assertion each, in `crates/unsafe/proven-index` as D4's three
(ADR-218 D1). Nothing is filled ahead and nothing changes for the program:
`extend` stays `extend`.

The gain is the growth path itself, not only its test. The growth path hands
the list's address to a call, so in a loop that appends, the list's length,
pointer and capacity are read from memory and the length written back on
every turn; with the path gone nothing in the loop takes the address, and the
optimiser keeps them in registers. A program that knows how much it writes
says it once (`Vec(capacity: n)`), and every append the walk can tie to it
costs a store.

What the walk proves of a list's growth is used as what it proves of an index
is. The number that decided it: in Base85N's decoder, which writes into room
laid out once as its Rust crate does, the append's growth path cost 4 to 6
instructions per group of 47.

**Across a call** ([#3126](https://github.com/Nikaia-Foundation/Nikaia/issues/3126)): a function that takes a list
`mut` and appends to it a count its parameters say (`K`) has the room it
needs as a derived precondition, `xs.len() + K <= capacity`, proved at each
call as an index's is (ADR-contracts-v1 D4, D11), and the room inside is known from
it. Where every append in it is proved, the walk also derives what the call
leaves: the room unchanged and `xs.len() <= old + K`, with `old` the length
at the call, so a caller's loop that calls it each turn is proved as the
same loop written out. Both are derived, never written: `capacity` is not a
word an `assert` may say, since Rust may give more room than asked and the
program would read a value that differs between machines (Part I 1.2). A
written form is a later decision, taken where derivation reaches its limits.

**How `K` is read, a helper handing the list on and a helper appending in a
loop** (derived only): `K` is read off the function's text alone, so what a
call leaves holds whatever the walk proves inside the function, and no walk
has to come before its callers'. Every append fits the room where the call
proved `xs.len() + K <= capacity`, so none grows the list, which is what
"every append in it is proved" asks. A `push` counts one, an `extend` of items
written out their number, an `if` the larger of its branches, and a path a
`return` ends what it appended until then. A loop counts the items of one
turn times its turns, where a range `a..<n` (`a..=n` one more) or a counter
(`let mut i = a` in the same block, `while i < n`, stepped once per turn by
`i += s` as a statement of its own, bound nowhere else, no `break` or
`continue`) bounds them by `n`, a number or a whole-number parameter the body
never binds again, `a` a number not below `0`: `K = c * n + d`, and the call
proves `0 <= n` as well before it leaves anything. A call that hands the list
to another function counts that function's `K`, its `n` read off the argument
(a number, or a parameter of the caller's), where that function only grows the
list: it is handed nowhere else, never bound anew, shortened or `reserve`d.
These counts are read callees first; a function in a cycle of calls,
recursion among them, gets none. Any other append (an
`extend` of a list, a loop no parameter bounds, a call of a function without a
count) gives no `K`: the function keeps `xs.len() + p <= capacity` for each
whole-number parameter `p` it compares, and its calls leave nothing.
`capacity` stays a word no `assert` may say.

### D14 — At `keep` a proved check stays, and one that fails names the proof.

At `proven-bounds-checks:keep` and `proven-overflow-checks:keep` a check the
walk proved is written exactly as an unproved one is: `a + b`, `xs[i]`
through `index::get`, with the language's check and no `unsafe`. What marks
it is the program's table of sites (Part III A.2, `__NIKAIA_SITES`), which
turns a failed check's place in the generated Rust into its `.nika` line: it
also lists the places of the checks the walk proved, by line and column of
the generated Rust. Where a check fails at such a place, the program stops as
a failed check of A.2 does, with the same exit code, and the panic hook
writes a message of its own that names the operation and the compiler as the
one at fault instead of the language's message. A failed check at any other
place says what it always says.

The code at `keep` costs nothing more than the language's checks; only the
table grows by the proved places. Where every proof holds, a program prints
the same at `keep` as at `remove` (D8); the message appears only where a
proof was wrong, which is a defect of the prover
([ADR-proof-kani-v1](adr-proof-kani-v1.md) D8), not of the program.

**Why.** At `remove` a wrong proof is undefined behaviour. `keep` is the
build that tests the proofs: the daily run on `main` builds the suite's
programs at `keep` ([ADR-proof-kani-v1](adr-proof-kani-v1.md) D7), and a user
who doubts a proof builds at `keep` and reads which one failed.

**Rejected:** Rust's debug assertions (`RUSTFLAGS="-C debug-assertions=on"`),
under which `proven::*` asserts its claim (D10). A property of Nikaia would
hang on a flag of Rust; the flag turns on the assertions of every crate and of
Rust's own library, which ADR-002 D5 keeps off; and a set `RUSTFLAGS` sends
`nikaia run` through Cargo, so the run would test another path than the one
that ships. A third level beside `remove` and `keep`: `keep` has no other
purpose than keeping the checks, and at the same cost it names the proof. A
safe twin `proven::checked::NAME` of each operation, called at `keep` where
the walk proved a check: the same test, but a call where the language writes
an operator, 2 % more instructions in the safe mode of `benches/brc`, and a
call at `opt-level=0`; the table says the same at no cost on the path that
runs.

### D15 — The names say what is acted on, the levels what happens to it; other words are refused naming these.

The setting is about checks, so it is `checks`, not one of `optimization`'s
words: `optimization` names optimizations that change nothing a program
means and keeps only `skip-free-at-exit` ([ADR-348](adr-348.md)). Each name
says what it acts on, the checks the walk proved (`proven-bounds-checks`,
`proven-overflow-checks`), and each level says what happens to them
(`remove`, `keep`), so no word is a negation and no pair of words reads as a
double one.

`remove-bounds-checks` and `remove-overflow-checks`, under `optimization` or
`checks`, stop the build with a message naming the `checks` word that
replaces them; `on`, `off`, `basic` and `aggressive` as a level stop it naming
`remove` and `keep`. `--bounds`' header says `proven checks: indexes remove,
operations remove` (or `keep`), in the setting's words.

**Rejected:** accepting those words beside these. Two spellings of one
setting are the confusion this decision removes, and a refusal that names the
word to write costs a user one edit.

## 5. Consequences

* Every build proves, and removes what is proved unless it says `keep`. A
  build that says `keep` pays the language's checks and nothing more.
* The emitted code writes `unsafe` at a second place besides a call into
  foreign code, and only where a proof stands behind it.
* A bound that is not found costs only speed, never a refusal. That keeps
  Nikaia on the "check what is not proved" side of the field, where Wuffs is
  on the "refuse what is not proved" side.
  [ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D5 lets a package move
  to the other side, and D6 and D11-D12 there refuse what outside data reaches.
* `--bounds` lists every site whose check `checks` may remove, proved or
  checked ([ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D10).

## 6. What this does not decide

* **`proving`'s levels**: their names, their budgets and the default, from
  the compile time over the whole corpus with `std` and the sites proved and
  refuted at each (D9).
* **Division by zero**, the third check nobody writes that ADR-contracts-v1 §6 names:
  [ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D2-D4 (refused where the
  walk shows it; its check is never removed).
