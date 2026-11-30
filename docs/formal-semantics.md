# A formal semantics of Nikaia? Decision basis

Owner's question 3 of [#796](https://github.com/Nikaia-Foundation/Nikaia/issues/796),
2026-10-24: before deciding, what a formal semantics is, where the work sits and
what it would look like. Companion to [`formal-verification.md`](formal-verification.md).
Nothing concrete needs it now: no program, user or
measurement waits on it. It is the precondition of claim (a), a compiler proved
to preserve meaning, which is not aimed at.

**How to read this paper.** It is a decision basis of 2026-10-24, and the
question it served is decided (*Decided*, at the end). Sections *The syntax is written*, *How a rule
becomes provable*, *Checking the rules without people* and *A reference
interpreter* were added on 2026-11-29 from the owner's discussion of the north
star ([`formal-verification.md`](formal-verification.md) section 5); they are
findings and ideas, not decisions. Issues that touch a formal semantics:
none for the language as a whole; "Write down the semantics of the reduced
Nikaia subset that copy-and-patch stencils are proved against" (#1593,
`blocked`, `future`) for a subset; termination, decided by the owner on
2026-11-30 (report first, require later; #1577).

## From zero

A program's **meaning** is what it does when it runs: the values it computes,
what it prints, where it stops. Today that meaning is written down in two
places: in the specification's prose (Parts I-III, about 6,700 lines), and in
what the compiler does, because a program is lowered to Rust and Rust decides
the rest. A **formal semantics** writes the meaning a third time, as rules in a
mathematical notation, so precise that a machine can check a proof about it.
It is to the prose what a grammar is to "a statement is roughly a line".

It has three parts: the **syntax** (which texts are programs), the **static
semantics** (typing, ownership, what is refused) and the **dynamic semantics**
(what a program does when it runs). The first exists already (*The syntax is
written*); the rest of this paper, the gaps included, is about the other two.

## The same three constructs, three ways

**Prose** (Part I, as written today):

* 2.2: *an arithmetic result that does not fit is an inconsistent program
  state, like an index past the end of a list or a division by zero, and the
  program stops.*
* 3.3: *a `while` loop repeats its body as long as its condition is true.*
* 3.4: *the `match` expression compares a value against a series of patterns*;
  `else` is *the arm taken when nothing above matched*.

**Formal, big-step** (one common notation; `σ` is the store, the values of the
names; `⇓` reads *evaluates to*; above the line what must hold, below it what
follows):

```
  ⟨e₁,σ⟩ ⇓ n₁    ⟨e₂,σ⟩ ⇓ n₂    n₁·n₂ ∈ [−2⁶³, 2⁶³−1]          ⟨e₁,σ⟩ ⇓ n₁    ⟨e₂,σ⟩ ⇓ n₂    n₁·n₂ ∉ [−2⁶³, 2⁶³−1]
 ───────────────────────────────────────────── MUL         ───────────────────────────────────────────── MUL-STOP
          ⟨e₁ * e₂, σ⟩ ⇓ n₁·n₂                                         ⟨e₁ * e₂, σ⟩ ⇓ stop(overflow)

      ⟨c,σ⟩ ⇓ false                         ⟨c,σ⟩ ⇓ true    ⟨b,σ⟩ ⇓ σ′    ⟨while c b, σ′⟩ ⇓ σ″
 ─────────────────────── WHILE-END        ──────────────────────────────────────────────── WHILE-TURN
  ⟨while c b, σ⟩ ⇓ σ                                   ⟨while c b, σ⟩ ⇓ σ″

  ⟨e,σ⟩ ⇓ v    armᵢ = pᵢ => eᵢ    ∀j<i: match(pⱼ,v) = no    match(pᵢ,v) = θ    ⟨eᵢ, σ ∪ θ⟩ ⇓ r
 ───────────────────────────────────────────────────────────────────────────────── MATCH
                          ⟨match e { arm₁ … armₖ }, σ⟩ ⇓ r
```

plus one rule per pattern shape for `match(p,v)` (seven plus eight in 3.4), a
rule for `stop` passing outward through every construct (*an `e₁` that stops
stops the product*), and the typing rules beside them: for example *a `match`
over an enum is complete when every variant is named*, the static side of
`NK1151`, which is what makes the `∀j<i … no` never run off the end.

**What writing them found at once** (checked in Parts I-II, 2026-10-24):

* **Operand order is not stated.** 8.1.1 fixes *statement* order; nothing says
  whether `f() * g()` runs `f` or `g` first. MUL above silently chose left to
  right. With a `print` in each function the two choices are two different
  programs; today Rust's left-to-right decides. Part I still states no
  operand order (2026-11-29).
* **Which `stop`?** 2.2 says *the program stops*; A.2 of Part III gives the
  exit status; the text a user sees is Rust's panic message. A formal rule must
  say whether the message is part of the meaning.
* **Big-step says nothing about a loop that never ends**: WHILE-TURN has no
  derivation then, which is the same as "no meaning". Non-termination, `async`
  pauses and `overlap` need small-step rules (one step at a time) or a
  coinductive reading. That is a choice of style with real cost.
* **A `match` reads what it binds** (3.4, 6.5): whether an arm takes a view or
  moves the value changes what `s` is afterwards. `σ ∪ θ` above hides that; the
  real rule needs a store that knows owned, viewed and moved places.

## The syntax is written

Of the three parts of a semantics, the syntax exists already in a formal
notation: the PEG of the `grammar!` block in `crates/nikaia/src/parser/mod.rs`
(about 430 rules), which the compiler parses with, moving to
`crates/nikaia-std/src/compiler/parser_grammar.nika`
([ADR-grammar-syntax-v1](specification/adr/adr-grammar-syntax-v1.md)). What it
lacks to be the normative syntax: the specification does not cite it, six of
its rules are Rust outside it, and its ordered choice makes the order of its
alternatives part of what it says. A round trip `parse(fmt(t)) == t` would tie
it to the formatter. Everything below is about the other two parts.

## How a rule becomes provable

Take the rule for `*` (Part I 2.2: *an arithmetic result that does not fit
is an inconsistent program state, and the program stops*). Three pieces make
it provable, each written as a definition; in Nikaia, as a pure function that
never runs in the compiler and only stands for a meaning (a sketch):

```nika
enum Outcome { Value(i64), Stop }

// Part I 2.2
fn means_mul(a: i64, b: i64) -> Outcome sync {
    let p = a as i128 * b as i128          // exact
    if p < -9223372036854775808 || p > 9223372036854775807 {
        return Outcome::Stop
    }
    return Outcome::Value(p as i64)
}
```

1. **What Nikaia means**: `means_mul` above, one definition per construct,
   each citing its section.
2. **What the emitted code means**: a model of the few Rust operations the
   lowering writes, `checked_mul` where nothing is proved, a plain `*` (which
   wraps in a release build) where the check is dropped.
3. **The lowering rule as a relation** between the two.

The proof obligation is then one closed formula **per rule**, not per
program: for all `a` and `b`, where the facts that allowed dropping the check
hold, `means_mul(a, b) == Value(rust_mul(a, b))`. Our solver proves it and
writes a certificate, the checker replays it, and z3 or cvc5 can prove the
same formula through the SMT-LIB export (ADR-270 D6). What is missing for this
rule is non-linear arithmetic ("Products and quotients of two unknowns",
#386).

**Where it gets hard.** Arithmetic and indexing are rules that stand alone. For
`while`, `match`, calls or ownership the statement becomes "for **every**
program, the emitted code does what the Nikaia program means". That needs the
full semantics of both sides and **induction over the structure of programs**:
what CompCert did in Coq. Whether our prover can grow that far, with induction
over trees and quantifiers, each step with a certificate for the small
checker, is the north star's research question.

**A step between: validation per build.** Instead of "for every program",
each build proves "this function and its Rust are equal". It needs no
induction over all programs, costs solver time per build, and not every
function will pass. It is how seL4 checks its binary.

**What it asks of the specification**: a second, formal form beside the prose,
in the three pieces above. Which form governs where they disagree has to be
decided; the Wasm specification has both and its formal rules govern.
`STYLE.md` would have to admit a notation; if the notation is Nikaia itself,
the rule that our tools are written in Nikaia holds and the rules are
executable, so the specification's examples can be run against them.

## Checking the rules without people

A proof shows that the compiler fits the rules; no proof can show that a rule
says what was meant, because what was meant is written nowhere formal. What
the language **should** mean is a choice, made by the owner as today; it is a
decision, not a check. Everything after it can be done by machine. A rule
written wrong leaves traces a machine finds:

1. **Properties proved of the semantics**: every rule total (an outcome for
   every input), the meaning unique (where concurrency does not allow several
   on purpose), type safety (a program the checker accepts never gets stuck),
   laws of the operations (`means_mul(a, b) == means_mul(b, a)`, a `Value`
   always inside its type).
2. **Two independent formulations proved equal**: the same meaning written
   twice, differently (big-step and small-step), from separate sources and by
   different models. A shared mistake is not ruled out, only unlikely.
3. **Agreement with formal models that are not ours** where they overlap:
   integers with the SMT-LIB theories z3 and cvc5 work in, the emitted Rust
   with the model Kani and CBMC work in (or MiniRust), floats with IEEE-754 as
   these tools formalise it.
4. **One form governs**: the formal rules are the specification and the prose
   explains them, so no step compares the two by hand; a disagreement is a
   defect of the explanation.

## A reference interpreter

A second implementation from the same specification, by the same kind of
author, can carry the same misreading; then a comparison finds nothing, and
it proves nothing either. What it does find are defects only one side has
(optimisations, dropped checks, the runtime, rustc), and an executable
specification can be tried on examples. Rules written in Nikaia (above) give
the second without building a second compiler; for the first, generated
programs with an oracle ([`formal-verification.md`](formal-verification.md)
7.5) need no interpreter. So the north star does not ask for one.

## What it would be used for

1. **Finding gaps in the prose**, as above: the cheapest and surest gain.
2. **The statement claim (a) is proved against** (semantic preservation): no
   formal source semantics, no theorem.
3. **The meaning the prover reasons about.** Today *proved* means proved about
   the compiler's own reading of a program (ADR-270's certificates are checked,
   the facts they start from are not). A formal semantics is what a soundness
   proof of the prover, or of the checker, is stated over.

## Where the work is

| Part of the language | Difficulty | Why |
| :--- | :--- | :--- |
| Syntax | **written** | the grammar; declaring it normative and a round-trip test (*The syntax is written*) |
| Integers, overflow, `wrapping_`/`checked_`, `if`, loops, `match`, structs, enums, calls | low | textbook; the rules above; floats need IEEE-754 as a library |
| `T?`, `??`, `throws`/`try`, `panic`, `break`/`continue`/`return` | low-medium | one outcome kind each, passed outward |
| Ownership, `ref`, views, the four doors (Ch. 6), the tether and the ledger | **high** | RustBelt and Stacked/Tree Borrows show the size: research-level; the typing side (what is refused) is larger than the running side |
| `async` by default, `overlap`, `spawn`, `user_parallelism` (Ch. 8) | **high** | needs small-step, interleavings and a memory model for shared data |
| `comptime`, build-time code (Part II) | medium | the same rules run at build time; the hard part is what the build may observe |
| Traits, generics, monomorphisation | medium | elaboration into a core first, then the core's rules |
| Text (bytes, scalars, graphemes), collections, `std` | medium, large | each `std` entry is a rule or a model; Unicode tables as data |
| Effects, input/output, `extern "C"`, `unsafe`, `assume` | outside | modelled as an oracle; `unsafe` is where the semantics stops promising |

Rough size, from comparable work and from memory, not measured: a core
(first two rows, no ownership, no concurrency) is a few hundred rules, some
thousands of lines in a proof assistant; the whole of Part I with ownership
and concurrency is comparable to the Wasm or CompCert C semantics, tens of
thousands of lines and person-years.

**Tools.** A machine-checked proof today needs a proof assistant: Lean 4, Rocq
(Coq) or Isabelle (Wasm has all three; CompCert Rocq; CakeML HOL4); the K
framework gives executable semantics with less proof power. Rules written in
Nikaia keep the rule that our tools are Nikaia and can be run, but today they
cannot be proved: the prover is linear arithmetic, not a logic for theorems
about programs. Whether it can grow into one is the north star's research
question; under it an outside proof assistant would be one more independent
check, not the foundation, and whether one may enter the repository at all is
the owner's.

## Cheaper forms, in order of cost

| Level | What | Serves | Cost |
| :--- | :--- | :--- | :--- |
| 0 | Prose as today; the syntax already a grammar the compiler parses with | - | - |
| 1 | Paper rules for a core, beside the prose (as the Wasm specification does), not machine-checked | gaps (1) | small; drifts unless kept with the prose |
| 2 | **Executable semantics**: the rules as Nikaia functions, one per rule, each citing its section, run on the specification's examples | gaps (1), a check of the rules themselves | medium; not a reference interpreter beside the compiler (*A reference interpreter*) |
| 3 | Mechanised core in a proof assistant; type soundness of the core | (2), (3) for the core | large; another language |
| 4 | CompCert-style preservation of the lowering | (2) in full | person-years |

## Risks

* **Freezing too early.** The language moves every day; each change
  to Part I would change rules too. Level 1 or 2 bounds that to the core.
* **Drift.** A third description that disagrees with the prose and the
  compiler is worse than two; it needs a check that ties it (level 2 runs the
  specification's examples against the rules; *Checking the rules without
  people*).
* **The wrong target.** The meaning is partly Rust's today (the panic text,
  operand order); formalising Nikaia without settling those formalises the
  lowering's accidents.
* **Cost against self-hosting**: every builder on semantics is one not on #125.
* **Without level 3**, *proved* (claim b) stays
  relative to the compiler's reading; a prover bug that agrees with itself is
  not caught.

## Decided

The owner (#796, question 3, 2026-11-30): a **proof of concept** of level 2,
for three constructs only, `*` with its stop on overflow, `while` and `match`
(*The same three constructs, three ways*): the rules as pure Nikaia functions,
each citing its Part I section, run against that section's examples ("A formal
semantics in Nikaia, as a proof of concept", #3006). The prose stays normative;
a rule that disagrees with it is a finding. Whether the work goes further, the
other levels, a notation for `STYLE.md` and whether a proof assistant may enter
the repository are decided after its findings.
