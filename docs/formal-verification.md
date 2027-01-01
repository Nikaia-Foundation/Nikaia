# Verification in Nikaia: where it stands, what is decided, where it could go

The way in for anyone who wants to know what Nikaia can prove about a program,
how far the compiler proves itself, and where each of these is decided. The
page collects and points; it does not decide. A decision lives in an ADR, an
owner's answer on an issue, or an issue's *Done when*; what the prover reads
today is shown in the guide, whose examples CI runs against the compiler.

Written 2026-11-29 ([#796](https://github.com/Nikaia-Foundation/Nikaia/issues/796)).
Its companion on the meaning of the
language is [`formal-semantics.md`](formal-semantics.md).

## 1. What a program can prove today

Nikaia proves claims about the program it compiles, with no second language:
a claim is an `assert`. Shown with runnable examples in
[`guide/contracts.md`](../guide/contracts.md) and
[`guide/prover.md`](../guide/prover.md).

* **Contracts** ([ADR-contracts-v1](specification/adr/adr-contracts-v1.md)): an `assert` at the
  top of a function is its precondition, proved at every call or carried back
  to the caller (D5); a claim about the value every `return` hands back is its
  postcondition (D17), which a caller proves with; a `pub fn`'s contract is
  published in its package's ledger. There is no `requires` or `ensures`
  clause, on purpose.
* **Loop invariants** are found by the compiler
  ([ADR-prover-loops-v1](specification/adr/adr-prover-loops-v1.md) D5); an `assert` inside the loop
  may be one (D3), and writing one is never required. Unlike Dafny or SPARK, a
  program never has to write quantified invariants or ghost variables: the
  compiler is to find those too, a fact about every slot of a table among them
  ("Invariants over every slot of a table: array smashing as a strategy of
  ADR-prover-loops-v1 D5", [#770](https://github.com/Nikaia-Foundation/Nikaia/issues/770),
  being prepared).
* **Named properties** ([ADR-381](specification/adr/adr-381.md), built in
  #797): a pure (`sync`) `bool` function of one argument in a claim, such as
  `assert(is_sorted(xs))`, is proved by name, carried to the callers and known
  after a postcondition; its body is not read.
* **Index and overflow checks** are proved where they can be and dropped
  ([ADR-prover-checks-v2](specification/adr/adr-prover-checks-v2.md) D11); the rest stay checks.
* **Recursion, partly**: a postcondition holds at the function's own
  recursive call, induction for partial correctness. That every loop and call
  ends is not proved yet; the compiler is to find a decreasing measure itself,
  as it finds invariants, and report each loop and recursion first (decided,
  section 4; [#1577](https://github.com/Nikaia-Foundation/Nikaia/issues/1577)).

What it does not reach yet is shown, with examples CI runs, in
[`guide/prover.md`](../guide/prover.md) (*Where it stops today*); each gap has
an issue in section 4.

## 2. Why a proof is trusted

* **The solver is not trusted.** Every proof comes with a certificate, and a
  small checker replays it before a check is dropped
  ([ADR-270](specification/adr/adr-270.md) D5): LRAT-like clause steps,
  Farkas combinations, integer rounding. The checker is
  `packages/logic` (`logic_lia`, `logic_alethe`, `logic_search`, about 2,200
  lines); it is the kernel everything else rests on.
* **The proof book**: each answer is in the committed `nikaia.proofs`, keyed by
  the hash of its question in normal form, and is checked again when read
  (ADR-270 D19). A found invariant is kept there with its origin.
* **Checked by tools that are not ours**: which tool checks which layer, and
  how far that stands, is the table in section 6.

## 3. How far the compiler proves itself

The target is **claim (b)**: the compiler's Nikaia code proved free of run-time
errors, every index, overflow and division proved or guarded, and then
`unproved-checks = "error"` the default ("Claim (b) reached",
[#2555](https://github.com/Nikaia-Foundation/Nikaia/issues/2555)).

The figure, one row per measurement with `nikaia lower-std --bounds
--asserts`, which checks each file of the compiler's Nikaia code with the
package beside it, summed by `scripts/proved.nika` (about five minutes on one
machine):

| Date | Commit | Files | Indexes proved | Steps proved |
| :--- | :--- | ---: | ---: | ---: |
| 2026-11-07 | dffa3bc | - | 2,026 / 3,757 (54 %) | 1,232 / 2,302 (54 %) |
| 2026-11-29 | cd0f9070 | 275 | 3,316 / 4,189 (79.2 %) | 1,604 / 2,457 (65.3 %) |

`proved.nika` also prints the unproved sites by reason; their history is in
the comments of #1053. How often the checks speak on the whole compiler, and
how often wrongly: [`analysis-at-scale.md`](analysis-at-scale.md). What may be
said today, measured: "the compiler's Nikaia code proves 79 % of its indexes
and 65 % of its arithmetic and checks the rest; no unproved `assert` builds;
every dropped check rests on a checked certificate".

**What is trusted today**: rustc and LLVM, the lowering of Nikaia to Rust, the
Rust part of the compiler, `nikaia-std` and the runtime, the crates the
compiler uses, the certificate checker, the operating system.

## 4. Decisions, and where they stand

| Decision | Where | Stands |
| :--- | :--- | :--- |
| Claim (b) is the goal | owner, 2026-10-24, on #796 | in work, #1053, #2555 |
| 100 % of the checks proved; at the end `unproved-checks = "error"` by default | owner, 2026-10-31 and 2026-11-09, on #1053 | in work, #2555 |
| No `assert` is written into the compiler to raise the figure: what can be derived is derived; a written contract states an interface rule | owner, 2026-11-08, on #1053 | holds |
| "Formally verified" is not written in `README.md`, on the website or in `guide/` until the lowering is proved to preserve meaning | owner, 2026-10-24, on #796 | holds |
| A formal semantics starts as a proof of concept: `*`, `while` and `match` as rules in Nikaia, the prose normative; whether it goes further is decided from its findings | owner, 2026-11-30, on #796 | ready, #3006 |
| A contract is an `assert` | ADR-contracts-v1 | built |
| Nobody has to write an invariant; an `assert` may be one | ADR-prover-loops-v1 D3 | built |
| A pure `bool` call is a named property | ADR-381 | built (#797) |
| A proof is used only with a checked certificate | ADR-270 D5 | built |
| Kani checks the proved facts on the emitted Rust, in a run on `main` beside the CI, never in front of it | ADR-proof-kani-v1 D1-D8 | decided; issues #2721, #2724, #2725, #2727 |
| **Termination is reported first, then required**: the compiler searches a decreasing measure with ADR-prover-loops-v1's machinery and reports each loop and recursion as proved to end, meant to run forever (`while true`) or unknown, refusing nothing (option 2); the aim is option 3, proved or marked or refused, with a written `decreases` only where the search fails, decided on the count option 2 gives | owner, 2026-11-30, on #1577; [ADR-termination-v1](specification/adr/adr-termination-v1.md) | decided, not built |
| **The Kani switch holds for every lowering**: `test`, `build`, `check` and `lower-std`, so the compiler itself is checked; the run stays on `main` | owner, 2026-11-29 | decided; ADR-proof-kani-v1 D1 and D7 still say `nikaia test` and the tests' crates, and change after the owner has reviewed the ADRs |

Open:

| Question | Where |
| :--- | :--- |
| How far a formal semantics goes, after the proof of concept | #3006, basis [`formal-semantics.md`](formal-semantics.md) |
| Whether a proof assistant may enter the repository | `formal-semantics.md`, never asked |
| A rule over every element; `std`'s sorted contracts | "Facts about data, steps 2-3" (#798) |
| What a function hands back as a fact for its callers | #2552 |
| Products and quotients of two unknowns | #386 |
| A counter per consumed item | #432 |
| Lists of lists | #385 |

## 5. The north star (a research question, not a decision)

Discussed with the owner on 2026-11-29. Whether Nikaia takes this direction at
all is open; it is written down so the discussion can go on from here.

> Can Nikaia build the means for the compiler to prove itself formally, where
> the only ingredient from outside is independent tools that check single
> components against each other: Kani on the emitted Rust, z3 and cvc5
> against our own solver, Carcara against our certificates?

The checks by outside tools are not an extra: they break the circle. A
compiler that proves itself with itself convinces only if every layer is
checked by something that does not come from the same code. For a language
built with AI that is the point of it.

## 6. What the north star would need

| Needed | Today | Issues |
| :--- | :--- | :--- |
| Something to prove against: a formal semantics of Nikaia, written in Nikaia | the syntax is a grammar; the rest is prose | none for the language; #1593 for a subset |
| A logic that can state compiler properties: quantifiers over lists, trees and maps, induction, non-linear arithmetic, termination | linear arithmetic, named properties, partial induction; termination decided (report first) | #798, #1577, #386 |
| Specifications in the compiler's code, which the owner's rule of 2026-11-08 has to tell apart from an `assert` that only raises the figure | 4 contracts in 275 files | none |
| A small kernel: every new form of reasoning gets a certificate format and a checker rule, and the checker stays small | the certificate checker | #1104 (free of run-time errors) |
| An independent check for every layer | see below | |

| Layer | Checked by | Stands |
| :--- | :--- | :--- |
| Solver | z3, cvc5 | partly: the solver's answers compared with z3's (#1989) |
| Certificates | Carcara | the `R` and `S` certificates of `packages/logic`'s book, written as Alethe by `lg_alethe_of` and checked by Carcara 1.2.0 once a week on `main` (`tools/alethe`, `.github/workflows/certificates.yml`; owner, 2026-12-24; before that on every push): 50,609 checked, none invalid, none left unwritten (2026-12-20); a key no build dumps is not checked (#4258) |
| Proved facts on the emitted Rust | Kani | decided ([ADR-proof-kani-v1](specification/adr/adr-proof-kani-v1.md)) |
| Proofs on programs the suite does not reach | generated programs built at `off` (ADR-prover-checks-v2 D14) | "Generated programs and raw-sink test variants find wrong proofs the suite does not reach" ([#2730](https://github.com/Nikaia-Foundation/Nikaia/issues/2730), `blocked`) |
| The kernel itself | proved sound by Nikaia's own prover; the circle cut by Carcara on the Alethe exports, Kani on the lowered checker and a second verified kernel (ADR-270 D30) | open: the Alethe exports (#4258, #4259), the rules' claims (`alethe` lane) |
| The lowering Nikaia to Rust | a proof per rule (section 7.3) | open |
| The parser | round-trip against the grammar | open |
| The semantics itself | properties, a second formulation, outside models ([`formal-semantics.md`](formal-semantics.md)) | open |

A proof assistant (Lean, Isabelle) would under the north star be one more
outside check, as Carcara is for Alethe, not the foundation; nothing of it
would run in the compiler. rustc, LLVM and the hardware stay outside the
claim unless the backend changes (section 7.4).

## 7. Ideas and findings of 2026-11-29

None of these is decided; each is a starting point.

### 7.1 Showing that Kani checked our facts, and nothing else

Many facts are found by the compiler and stand only in `nikaia.proofs`, not in
the source. Their key there, the hash of the question, is their identity. Two
things would close the chain from a dropped check to Kani's verdict, without a
person:

* **Completeness**: the emitter writes the fact's hash beside each Kani
  attribute; after the run a tool matches every dropped check, the facts it
  rests on and Kani's verdict per hash. A hash without *verified* (a loop
  unwound only to a bound, a function without a harness) is reported, and
  that check counts as not checked by Kani.
* **Fidelity**: the Rust expression in the attribute is read back, brought into
  the same normal form and hashed; the hash must equal the key in
  `nikaia.proofs`. The attribute must then be written so that Rust reads it
  exactly as the prover does (no overflow of its own: `i128` or Kani's
  mathematical integers), and one fact per attribute, so a failure names it.

The emitted Rust already has a source map to the `.nika` lines
([ADR-300](specification/adr/adr-300.md) D9); a written `assert`, a loop and a
function would get entries for their attributes. ADR-proof-kani-v1 decides
that a fact is an obligation, never an assumption (D4); the hash, the
completeness check and the read-back are not in it.

### 7.2 Kani's limits we will meet

* Loop contracts cover `for` over array, slice, `Iter`, `Vec`, `Range`,
  `StepBy`, `Chain`, `Zip`, `Map`, `Enumerate`; other loops are unwound to a
  bound (ADR-proof-kani-v1 D5). Where an invariant is given, nothing is
  unwound.
* A harness needs values Kani can choose: integers, `bool`, a `Vec` up to a
  bound (D6). The compiler's functions take trees, texts, maps and state; for
  the compiler this is the largest limit.
* Non-linear arithmetic, division and floats are expensive in its SAT
  encoding; a run may end in time rather than in a verdict.
* Recursion without a contract is unwound; `extern "C"` needs a stub with a
  contract; threads and `async` are supported only in part (from memory, to
  be probed); explicit SIMD types and intrinsics only in part (from memory, to
  be probed).
* Contracts are unstable features on Kani's own nightly toolchain.

With 7.1's completeness check none of this passes silently.

### 7.3 Loops the emitter writes itself

Kani reads Rust before LLVM, so what LLVM vectorises is invisible to it and no
problem. A loop the emitter writes that is not in the source is: a chain
written as one loop or two levels ([ADR-chain-loop-v2](specification/adr/adr-chain-loop-v2.md)),
or a vectorisation Nikaia would do itself while lowering (not decided or built
today; ADR-270 leaves vectorising to the backend). The prover's invariant
speaks of the source loop, which is no longer in the Rust. The way that fits:
**prove each transformation once, per rule**: "the block loop plus the rest
does what the scalar loop does". Kani then checks the facts of the source
loop, and the chain stays closed. Emitting scalar code in the Kani mode is
ruled out: Kani would check other code than what ships.

### 7.4 A copy-and-patch backend instead of Rust

Recorded for the future in "Write down the semantics of the reduced Nikaia
subset that copy-and-patch stencils are proved against"
([#1593](https://github.com/Nikaia-Foundation/Nikaia/issues/1593), waits on
the backend, #1235) and "Prove each copy-and-patch stencil against the
processor's Sail model" (#2549). What it would gain: a finite set of stencils,
each proved **once** against the processor's formal model (Sail for Arm and
RISC-V), with the proofs replayed by our checker; rustc, LLVM and even the C
compiler that made the stencils leave the trusted base; no second language,
only the semantics of a reduced subset of Nikaia; a vector stencil is proved as
any other. What it leaves open: the rules from the full tree to the subset,
x86 (partial models only), concurrency, and the speed of its code against an
optimising compiler, not measured.

### 7.5 Generated programs whose results are checked

Practical, and it finds defects across parser, checker, prover, emitter and
runtime, also where nothing is proved yet; #2730 starts it for the prover's
loops. The oracle, without people:

* the result known by construction;
* two runs that must agree: a call evaluated while building (`comptime`)
  against the compiled program, with and without dropped checks, later the
  Rust backend against the copy-and-patch backend;
* transformations that keep the meaning (a renamed binding, an extracted
  expression, a rewritten loop) must keep the result;
* a proved check that fails in a build at `off` is a wrong proof
  (ADR-prover-checks-v2 D14).

Two runs that share code share its defects; a comparison is as strong as the
two sides are independent. To readers outside, "N programs generated, no
difference" is easier to follow than a proof; it is not one.

### 7.6 Why not a reference interpreter

It can share a misreading with the compiler and proves nothing; the reasons,
and what takes its place, are in [`formal-semantics.md`](formal-semantics.md)
(*A reference interpreter*).

## 8. Background: the claims and the field

Three claims are honest and different: **(a) semantic preservation**, every
behaviour of the compiled program is one the source allows (what the field
calls a *formally verified compiler*); **(b) absence of run-time errors** in
the compiler's code (SPARK's silver level); **(c) verified components** (a
proved checker, a validated parser, a rule checked per build).

| Work | What is proved | Trusted base | Cost (from memory) |
| :--- | :--- | :--- | :--- |
| CompCert (Coq) | semantic preservation, C subset to assembly | Coq's kernel, the C and assembly semantics, assembler and linker | about 6 person-years first |
| CakeML (HOL4) | end to end, ML to machine code, bootstrapped inside the logic; also a proved SAT proof checker (cake_lpr) | HOL4's kernel, the ISA model | a decade, several groups |
| seL4 (Isabelle) | a kernel's C against its spec, the binary against the C by translation validation | Isabelle, the spec, the hardware model | about 20 person-years |
| Alive2, Cranelift's ISLE checks | each optimisation or lowering rule with an SMT solver | the solver, the IR semantics | small per rule |
| SPARK, Dafny, F*, Verus | programs free of run-time errors or correct against contracts | the verifier and its compiler | per program |

The requirements as classed on 2026-10-24, with their categories, are in this
file's history; what of them is still open is in sections 4 and 6.
