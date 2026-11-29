# A formally verified compiler? Decision basis

Owner's question, 2026-10-24, [#796](https://github.com/Nikaia-Foundation/Nikaia/issues/796). Nothing concrete
needs the answer now: no user, program or measurement waits on it. It is a
question of direction, asked because self-hosting (#125, about 69 % then)
puts the compiler's own code within reach of the language's own proofs.

**How to read this paper.** It is the decision basis of 2026-10-24, decided in
section 6; its prose is a snapshot and goes out of date as the compiler moves.
What stays comparable: the **target** is the decision (section 6) and the
issues in the last column of section 3, with their status labels and *Done
when*; **what the prover reads today** is shown in [`guide/prover.md`](../guide/prover.md)
and [`guide/contracts.md`](../guide/contracts.md), whose examples CI runs
against the compiler (`tests/page-examples`); **the figure** is the dated table
in section 2, one row per measurement with its commit. Section 2's list of
what is reached was last probed on 2026-11-29.

## The topic from zero

Nikaia proves things about the programs it compiles. In

```nika
fn clamp(x: i64, lo: i64, hi: i64) -> i64 sync {
    assert(lo <= hi)
    let mut r = x
    if x < lo { r = lo }
    if x > hi { r = hi }
    assert(r >= lo && r <= hi)
    return r
}
```

`nikaia lower --asserts` reports both claims *proved*: the first at every call
the compiler sees, the second from the branches. No check is emitted for
them. A claim the prover cannot show refuses the build (`NK1300`, ADR-380); an
index or an arithmetic step it cannot show keeps its run-time check
(`--bounds` lists which). The proof is not taken on the solver's word: a
small checker replays a certificate (LRAT-like clause steps, Farkas
combinations, integer rounding; ADR-270 D5) before a check is dropped.

A **formally verified compiler** is something else: a machine-checked proof
that the compiler *preserves meaning* - every behaviour of the compiled
program is a behaviour the source program allows. The question is how much of
that the language's own proofs, applied to the compiler's own Nikaia code, can
reach, and what an honest name for the result is.

## 1. What the term means in the field

| Work | What is proved | Trusted base | Cost |
| :--- | :--- | :--- | :--- |
| CompCert (Coq) | semantic preservation, C subset to assembly, for the optimising passes | Coq's kernel, the formal C and assembly semantics, assembler/linker, an unproved front part | about 6 person-years first, ~100 k lines of proof (from memory) |
| CakeML (HOL4) | end-to-end, ML to machine code, and the compiler bootstrapped *inside* the logic | HOL4's kernel, the ISA model | a decade, several groups |
| Vellvm (Coq) | a formal semantics of LLVM IR, some passes verified | Coq | research, partial |
| seL4 (Isabelle) | a kernel's C proved against its spec, and the binary checked against the C by *translation validation* of gcc's output | Isabelle, the spec, the hardware model | about 20 person-years |
| Alive2, Cranelift's ISLE checks (Crocus), Wasm validators | translation validation or rule-by-rule checks with an SMT solver: each optimisation or lowering rule, not the whole compiler | the solver, the IR semantics written for the tool | small per rule |
| SPARK "silver", Dafny, F* | *programs* proved free of run-time errors or correct against contracts; not compilers | the verifier and its compiler | per program |

Three claims are honest and different: **(a) semantic preservation** (CompCert,
CakeML); **(b) absence of run-time errors** in the compiler's code (no panic,
overflow, out-of-range index; SPARK's silver level); **(c) verified
components** (a certified checker, a validated parser, a rule checked per
build). Only (a) is what the field calls a *formally verified compiler*.

**Our trusted base** today: rustc and LLVM (unverified, with known
miscompilations), the lowering of Nikaia to Rust, the Rust half of the
compiler (~31 % then) and of `nikaia-std` and the runtime, the crates (`winnow`,
`clap`), the certificate checker, the OS.

**Is there a formal semantics?** No. Parts I-III (about 6,700 lines) are
precise prose: rules and refusals, not typing judgements or an operational
semantics. The syntax is the exception: it is written down as a grammar in a
formal notation, the PEG of the `grammar!` block in
`crates/nikaia/src/parser/mod.rs` (about 430 rules, in `winnow-grammar`'s
notation), which the compiler parses with; it moves to
`crates/nikaia-std/src/compiler/parser_grammar.nika` in the grammar syntax of
[ADR-grammar-syntax-v1](specification/adr/adr-grammar-syntax-v1.md) (the
lexical rules so far, #557). It is not normative: the specification does not
cite it as the definition of the syntax, six of its rules (`extern rule`:
number literals, line breaks, docs) are Rust outside it, and its line-break
handling is state the actions keep; the Nikaia grammar has no state (D3) and
makes the line breaks built-ins (D1, D2). Part of a program's meaning is
defined by its lowering to Rust, and Rust has no complete formal semantics
either (MiniRust and RustBelt cover cores). So claim (a) has today no
statement it could be proved against; that is the first missing piece, not
the proofs.

## 2. What the language proves today (probed on `target/fast/nikaia`)

* Linear integer arithmetic over bindings that do not change, `let mut`
  followed through assignments and both sides of an `if`, struct rules
  (ADR-369), `comptime` values; refutation with a model (`NK1207`);
  certificates checked before use.
* **Contracts, written as `assert`** (ADR-269): an `assert` at the top of a
  function is its precondition, proved at every call or carried back to the
  caller (D5); a claim about the value every `return` hands back is its
  postcondition (D17), and a caller proves with it; a `pub fn`'s contract is
  published in its package's ledger. There is no separate `ensures` or
  `requires` clause, on purpose: a contract is an `assert`. Probed
  (2026-11-29): `clamp2` with `assert(r >= lo && r <= hi)` before its
  `return` gives its caller `c >= 0 && c <= 100` for `clamp2(x, 0, 100)`.
* **Loop invariants** are found (ADR-361 D5), and an `assert` inside the loop
  may be one (D3): `assert(s <= i * 1000)` in a summing loop is proved with the
  invariant `… && s <= i * 1000 && …`, "found by closed forms and asserts".
  Writing one is never required.
* **Recursion, partially**: a function's postcondition holds at its own
  recursive call, which is induction over the calls for partial correctness:
  in `fact(n)` (`return 1` or `return r` after `let r = fact(n - 1)`),
  `assert(r >= 1)` is proved. A precondition is not carried back through a
  call that can come back to the function (ADR-269 D5); termination is not
  proved.
* Not reached: an `if` used as a value (`let r = if .. { lo } else ..`, then
  `assert(r >= lo)` is refused), a claim about a product of two unknowns
  (`assert(w * h >= 0)` is refused, though the overflow check of `w * h` is
  proved for bounded `w`, `h`), non-linear invariants (`2 * s == n * (n + 1)`
  after the summing loop), quantifiers over lists (`all_pos(xs)` does not give `xs[0] > 0`),
  strings, floats, heap shapes, termination (#1577), lemmas.
* **Named properties** (ADR-381, #797): a pure (`sync`) `bool` function of one
  argument in a claim is a name of the prover, proved by name, carried to the
  callers as a precondition and known after a postcondition; its body is not
  read. Probed: `assert(is_pos(x))` in `needs` and in its caller `gives` is
  proved at every call. Without `sync` the call is *not a comparison of whole
  numbers the prover reads*; the method form `xs.p()` is not a property yet.
* **The figure on the compiler's own code**, one row per measurement (the
  target is 100 %, #1053, and the switch to `unproved-checks = "error"`,
  #2555):

  | Date | Commit | Method | Files | Indexes proved | Steps proved |
  | :--- | :--- | :--- | ---: | ---: | ---: |
  | 2026-10-24 | - | `check --bounds`, each file alone | 214 | 802 / 1,473 (54 %) | 491 / 1,101 (45 %) |
  | 2026-10-31 | d206915 | `check --bounds`, each file alone | 246 | 965 / 1,821 (53 %) | 560 / 1,381 (41 %) |
  | 2026-11-07 | dffa3bc | `lower-std --bounds` (from #1053) | - | 2,026 / 3,757 (54 %) | 1,232 / 2,302 (54 %) |
  | - | 9bdbd5a | `lower-std --bounds --asserts` | 247 | 1,544 / 2,677 (57.7 %) | 923 / 1,633 (56.5 %) |
  | 2026-11-29 | cd0f9070 | `lower-std --bounds --asserts` | 275 | 3,316 / 4,189 (79.2 %) | 1,604 / 2,457 (65.3 %) |

  `check` on a file alone drops the code it cannot type (another file's
  types), so the first two rows count fewer sites and are not comparable with
  the rest. `lower-std --bounds --asserts` checks each file with the package
  beside it, summed by `scripts/proved.nika` (about five minutes on one
  machine); every build asks its checks through a loop (ADR-361 D14), so
  there is no second figure for `prove-through-loops`.

  On cd0f9070 no file is refused. The tools hold 304 `assert`s, 300 of them
  in tests (`checked when the test runs`); the 4 that are contracts are all
  proved. There are 4 `panic(` calls in 4 files. `proved.nika` prints
  `left at run time` 2,030: the 873 unproved indexes and 853 unproved steps
  (1,726 checks in the compiler as it runs), the 300 test asserts (counted
  again among the reasons as `(no reason)`, #2776) and the 4 panics. By
  reason: 516 read a counter, a loop or a length without a fact (#432),
  400 are a parameter no precondition bounds (ADR-prover-found-facts-v1 D11), 314 a counter a
  loop changes (ADR-361 D13), 100 the length of another list, 30 a product of
  two unknowns (#386), 9 an `if` or `match` value.
  The unproved sites keep their checks: a defect there stops the compiler, it
  does not miscompile silently. The `unsafe` in the compiler's Nikaia code is
  text the lowering writes, not code it runs.
* How often the checks speak on the whole compiler, and how often they are
  wrong: `docs/analysis-at-scale.md` (#1625). 3,569 warnings over 195,939
  lines; the seeded sample found no false alarm outside NK1111's migration
  notices.
* Where the bounds walk stops today (prover lane, 2026-10-31; work in #1053):
  it states a goal only below 2^62 (`solvable()` in `bounds_walk.nika`, #444),
  so a bound like `n <= 2^63 - 1` cannot prove `i + 1`; what proves it is the
  relative goal against an `i64` (`bounding_relatives`), and every length is
  such an `i64` (ADR-prover-walk-v1 D13). It keeps no type for a local, only for
  parameters. Its loop guesses are halves of the facts the loop starts with,
  never the prover's relational closed forms (`s == i`). (Its `if` join no
  longer forgets the names a branch changes: `xs[i]` after
  `if big { i = 9 } else { i = 3 }` on a list of 10 is proved, 2026-11-29.) A list's length is known where the
  checker records it (`std_lengths` / `sized_lengths`: a `.len()` receiver,
  a `for`'s collection), and below 2^60 only where its elements take space
  (ADR-prover-walk-v1 D11), which now includes a struct another tools file declares.
  `nikaia check --bounds FILE` checks a file alone (another file's struct is
  unsized there); only `lower-std --bounds` checks it with the package.

## 3. Requirements and their category

A reachable now with our tools; B some extensions; C large rebuilds of tools
or function, huge effort; D only with external tools (proof assistants, SMT
solvers) or major rework; E probably never.

| # | Requirement | Cat. | Why | Issues (2026-11-29) |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Count of proved / checked indexes, overflows and asserts in the compiler, tracked per commit | A | `--bounds` / `--asserts` exist; a sum over `tools/` (above) | Claim (b): today's proved figure of the compiler's Nikaia code measured and published (#1053, `ready`); Bounds reasons: split the catch-all by the form that blocks a site (#1105, `ready`); proved.nika: unproved test asserts are counted a second time as "(no reason)" sites (#2776, `decision`) |
| 2 | Differential testing: Rust stage against Nikaia stage | A | what every self-hosting move already does with the suite | Stage 1: `main`'s pipeline runs Nikaia end to end (#125, `note`) |
| 3 | Stage 2 fixpoint: the lowered compiler lowers itself byte-identically; reproducible build | A/B | ADR-294 D5; reachable once Stage 1 is | Stage 2: the lowered compiler lowers its own sources to byte-identical Rust (#126, `blocked`) |
| 4 | Absence of run-time errors in the compiler's Nikaia code (claim b) | B | prover extensions (`if` values, counters #432, products #386, fields #384, lists of lists #385, call results #2552), then each remaining check proved or turned into a guard; incremental, rides with the moves | Claim (b) reached: no unproved check left in std and the toolchain, and unproved-checks = "error" by default (#2555, `ready`), which needs #1104, #1103, #1105, #1634 (closed), #384, #385, #386, #798 and the decision on call results (#2552) |
| 5 | Absence of run-time errors in the certificate checker (the trusted kernel) | B | small and leaf-shaped; first candidate for item 4 | Claim (b): the certificate checker and the two tools panics at zero unproved checks (#1104, `ready`) |
| 6 | Parser against a formal grammar: the grammar declared the normative syntax, round-trip `parse(fmt(t)) == t` as a property test | B | the grammar is written down and is what the compiler parses with (section 1); missing: the specification citing it (once `parser_grammar.nika` holds the syntactic rules and no `extern rule` is left), the round-trip test, fuzzing (14.3); a proof of the parser is D | none |
| 7 | Local functional contracts on components (struct rules, preconditions on the tree, spans nest) | B | ADR-369 rules, preconditions (ADR-269 D5) and postconditions (D17) exist, written as `assert`; the compiler's code holds 4 contracts in 275 files (section 2), and by the owner's rule (2026-11-08, #1053) no `assert` is written into it to raise the figure: what the compiler can derive it derives, and a written contract states only an interface rule no caller can be derived from; what is missing is the prover reach for the claims such rules make | none |
| 8 | Contracts over collections and recursion (the checker's tables are consistent, a walk visits every node); the ladder from a named property (B, ADR-381) to rules over every element is [`facts-about-data.md`](facts-about-data.md) | C | needs quantifiers, inductive predicates, lemmas, termination measures: a Dafny-level verifier in our own tool; postconditions exist (ADR-269 D17), and a postcondition at a recursive call already gives induction for partial correctness | Facts about data, steps 2-3: a rule over every element the prover reads (#798, `decision`); Invariants over every slot of a table (#770, `decision`); Decision: should the compiler prove that functions and loops terminate (#1577, `decision`); step 1, named properties, is built (#797, closed) |
| 9 | Reference semantics (optional, not needed for claim b): an executable reference interpreter declared the meaning, compiled output compared with it | B/C | today's `interpreter` evaluates nothing (Stage 0); a new one, rule by rule ([`formal-semantics.md`](formal-semantics.md), level 2) | none |
| 10 | Mathematical semantics of Nikaia (formal grammar, typing, operational rules) | C/D | the grammar exists (item 6); typing and operational rules mean rewriting Parts I-II as a formal object; mechanised only in a proof assistant; levels and examples in [`formal-semantics.md`](formal-semantics.md) | none for the language; Write down the semantics of the reduced Nikaia subset that copy-and-patch stencils are proved against (#1593, `blocked`, `future`) for a subset |
| 11 | Soundness of the checker (well-typed programs do not go wrong; contracts imply rustc's borrow checker accepts) | D | needs item 10 and a proof assistant; rustc's borrow checker is a backstop for memory safety meanwhile | none |
| 12 | Translation validation of the lowering per build (each function's Rust equals its Nikaia) | D | needs items 10 and 13 and an equivalence checker; per-rule validation (Alive2/ISLE style) for arithmetic and indexing alone is C | none for the lowering; Prove each copy-and-patch stencil against the processor's Sail model (#2549, `blocked`, `future`) for the stencils |
| 13 | A formal semantics of the Rust the lowering writes | D | MiniRust/RustBelt are partial; a model of our narrow safe subset in a proof assistant | none |
| 14 | Semantic preservation of the lowering, CompCert-style (claim a) | D | items 10, 13 plus a proof per lowering rule; person-years. Inside our LIA prover it is E: that would turn it into a higher-order proof assistant | none |
| 15 | The Rust half of `nikaia-std` and the runtime | D | Kani, Verus, Creusot, Prusti, per function | CI: Kani proves the unsafe crates whose reasoning is arithmetic or a bit layout (#2554, `ready`) |
| 16 | rustc and LLVM in the trusted base removed | E | not ours; seL4-style validation of the binary is D at best, and a new back end moves the problem | none |
| 17 | Trusting trust beyond the fixpoint (diverse double compiling against an independent compiler) | D/E | needs a second independent Nikaia compiler; rustc stays the root | none |

## 4. Honest claims short of (a)

* **Now (A):** "the compiler's Nikaia code proves 79 % of its indexes and 65 %
  of its arithmetic (on cd0f9070, `nikaia lower-std --bounds --asserts`, §2) and
  checks the rest, 1,726 checks at run time; no unproved `assert` builds; every
  dropped check rests on a checked certificate"; "Stage 1 and the Rust stage
  agree on the whole suite".
* **With extensions (B):** "the proof kernel is free of run-time errors"
  (item 5), then "the compiler's Nikaia code is free of run-time errors"
  (item 4, claim b), "parser round-trip checked", "compiled programs agree
  with the reference interpreter".
* **Not to be said:** "formally verified compiler", until item 14 exists.

## 5. Recommendation

Do not aim at claim (a) now: it needs a formal semantics of Nikaia and of the
Rust we write, and an external proof assistant (items 10-14), which is a
second project of CompCert's size and would stall self-hosting. Do aim at
claim (b), because it is the language's own promise applied to itself, it
needs only prover extensions every user also gets, and it moves with the
self-hosting work rather than against it.

**First cheap step** (A, no compiler change): a small Nikaia program
(`scripts/proved.nika`, run with `nikaia run`, CLAUDE.md's helper-tool rule)
that sums the `--bounds` and `--asserts` counts over `tools/*.nika` and
prints one line, recorded with each self-hosting snapshot, so the share of
proved checks is visible beside the share of moved lines and a regression
shows. Everything else waits for the owner's answer.

The counting tool exists for `--bounds` (#1053): `nikaia lower-std --bounds
[--optimization NAME:LEVEL]... > REPORT`, then `nikaia run scripts/proved.nika
-- REPORT` prints the totals, the unproved sites by reason and the 15 files
with the most of them; with `lower-std --bounds --asserts` it also sums the
claims and the `panic` calls into `left at run time`, the lane's target 0
(#1053).

## 6. Owner's decisions (2026-10-24, #796)

* **Claim (b) is the goal**: the compiler's Nikaia code proved free of
  run-time errors. It rides with stage 1: the counting tool first, then the
  prover extensions (#386, #432, #388) as compiler work in the serial
  queue, the certificate checker (item 5) as the first file brought to zero
  unproved checks.
* **No "formally verified" in `README.md`, the website or `guide/`** until item
  14 exists; the honest claims of section 4 may be used once they are true and
  measured.
* **A formal semantics (item 10) is open**: the basis is
  [`formal-semantics.md`](formal-semantics.md).

## 7. What claim (b) needs, and what it does not

Claim (b) needs the prover and its checked certificates, applied to
`tools/*.nika`, and nothing that runs the program: no interpreter, no formal
semantics. What it needs beyond today is prover reach - `if` values, lengths
and counters (#386, #432, #388), then facts about what the compiler's tables
hold (an index stored in a node points into its table; [`facts-about-data.md`](facts-about-data.md),
#797, #798). An interpreter (item 9, `formal-semantics.md` level 2) is an
optional later stage, a test oracle for the lowering, not a step on this path.
