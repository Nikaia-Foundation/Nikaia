# ADR-body-steps-v1: Behind the Type Check a Body Is Read Only as Steps - One Table Says What Each Construct Does, One Computation Finds the Facts, a Small Checker Confirms Them, the Emitter Writes From Them

**Status:** Accepted
**Date:** December 28, 2026
**Answers:** whether who owns a value and what looks into it is worked out
once, from a table of rules, and read by checks and emitter alike
([#6154](https://github.com/Nikaia-Foundation/Nikaia/issues/6154),
alternative E; owner, 2026-12-28: the goal is the finished solution, not a
trial)
**Related:** [ADR-proven-lowerings-v1](adr-proven-lowerings-v1.md) (the
emitter's table, which D7 extends to every step);
[ADR-prover-graph-v1](adr-prover-graph-v1.md) D1 (the prover's fact program
of a function, which D8 has made from the steps);
[ADR-views-v5](adr-views-v5.md) and [ADR-tether-v1](adr-tether-v1.md) (the
rules for views and kept values, which do not change);
`docs/formal-semantics.md` (what a proof about the compiler needs)

## 1. Question

A Nikaia program does not write who frees a value or who borrows it; the
compiler finds it out. The checks, the emitter and the memory optimisations
all need the answer, and each walks the source tree and works out its part.
Where two parts disagree, or a part has no case for a construct, a correct
looking program ends in an internal error.

What is the one place that knows, who confirms that it is right, and what may
the parts behind it still decide for themselves?

## 2. How others do it

* **Rust** checks borrows on MIR, a small form made from the typed body, and
  generates code from the same form.
* **Swift** writes ownership into its intermediate form (OSSA) and verifies
  the form after passes.
* **CompCert** lets untrusted code search for a register allocation and a
  proved checker accept it.
* **Koka and Lean 4** derive freeing and reuse from one ownership analysis
  over a small core language.

All four have one form between source and output that is smaller than the
language. Nikaia takes that, CompCert's split of search and check, and the
table of ADR-proven-lowerings-v1.

## 3. Decision

### D1 - Behind the type check, a body is read only as steps.

Every function body is translated once into **steps** (D3). Every later part
of the compiler, checks, ledger facts, provers, optimisations and the
emitter, reads the steps and never the body in the source tree. A body is
what stands in a function, method, closure, test, bench or grammar action.

Before that line the source tree stays what is read: parsing, rewriting,
names, the type check, and evaluation at build time. Declarations (a struct's
fields, a trait's methods) are read as declarations everywhere.

### D2 - The type check hands over one record per expression.

The record has a fixed list of fields: the type, the type its position
expects, what a call resolves to, and the conversion that stands there. It
holds no text of the output and no decision of the emitter. No other table
keyed by a place in the source tree passes the line of D1. A further field is
a change of this record.

An expression whose type is not known is an error at that expression. The
type check does not read who owns what: it needs declarations only, so it
walks a body once.

### D3 - There are thirteen kinds of step.

| Step | Meaning |
|---|---|
| make | a new value |
| move | the value goes to another place; the old one is empty |
| look | a view into a place, to read it or to change it |
| copy | a second value |
| read | the place is read |
| change | the place is changed |
| free | the value ends |
| call | a callee runs; what it does to its arguments is its ledger line |
| branch | one of several blocks, by a condition or a pattern |
| loop | a block again |
| leave | out of a block, a loop or the function: `break`, `continue`, `return`, `throw` |
| start | a task begins and takes or borrows values |
| wait | the task's result is there; what it borrowed is free again |

* Each step carries its type and its place in the source.
* Blocks and loops stay nested as written; there are no jumps.
* A call such as `map` or `sort` stays one `call`.
* Places and views are numbered; a set of facts is a row of bits.
* The steps carry everything the emitter needs, so that it never has to look
  back.

A fourteenth kind is a change of this list: each kind costs a case in every
reader and in the proof of D9.

### D4 - One table says which steps a construct stands for.

The table is Nikaia data in the compiler's source with one entry per
construct of the language: each kind of expression, statement, pattern,
operator and part of a formatted text. A grammar's own patterns have a table
of the same shape. An entry holds the construct, its steps, and the section
of the specification that says so.

* A construct without an entry stops the compiler's own build.
* What a call does is its callee's ledger line. A line that does not say what
  a result which can look into something looks into is an error at that
  function, in `std` as in a program.

**Not known never counts as harmless**: no reader has a case "anything else".

### D5 - One computation finds the facts.

It goes over a function's steps until nothing changes: who owns, who looks
into what, what is read later, which value ends where. The sets of facts are
finite and only grow, so it ends, and the order does not matter.

Between functions only the ledger line counts. Callees go first; functions
that call each other in a circle are worked out together. Functions that do
not depend on each other can run side by side, and a function whose steps and
callees' lines are unchanged keeps its answer.

The coarser fact is the default. What it cannot decide is refused with a
reason in the user's words, never written and left to Rust.

### D6 - A small separate checker confirms the facts.

It searches nothing. It goes over the steps once and confirms that the facts
fit each step, that no value is used after it moved or ended, and that none
is changed under a view that is still read. It shares no code with D5. Its
refusal is an error of the compiler, names the step, and comes before Rust is
asked.

Its rules are at least as strict as Rust's for the form the emitter writes.
Rust's own check stays on; where it refuses what the checker accepted, an
entry or a rule is wrong and is corrected there.

### D7 - The emitter writes Rust from the steps and their facts.

Its forms are entries of the table of ADR-proven-lowerings-v1, extended from
the operations that drop a check to every step. It decides nothing about
ownership: whether a value is moved, copied, borrowed or reused stands in the
steps and their facts.

### D8 - The provers and the other facts read the steps too.

What a function touches, throws, whether it can pause or panic, its
recursion and its order are found on the steps. The prover's fact program
(ADR-prover-graph-v1 D1) is made from the steps.

### D9 - What has to be proved is named, and what is not proved is listed.

1. For each entry of D4: the steps mean what the specification says the
   construct means.
2. Once: facts the checker accepts exclude use after the end of a value and
   change under a view. This is one theorem over the thirteen kinds of step.
3. For each entry of D7: the Rust written does what the step says.

The search of D5 needs no proof. An obligation without a proof stands on a
list in the repository that may only shrink.

### D10 - Finished is a number, and an old part is deleted, not kept.

A tool counts what still stands outside this record: constructs without an
entry, tables keyed by the source tree behind the type check, files behind it
that read a body from the source tree, `std` lines that do not say what their
result looks into, expressions without a type, obligations without a proof.
It runs in the pre-push checks. While the part of this record that replaces a
kind of code does not exist yet, a new piece of that kind needs a written line
in the tool's list saying which step of the roadmap
([#6155](https://github.com/Nikaia-Foundation/Nikaia/issues/6155)) takes it in.
Once that part exists, its count may not rise.

A part has moved when the old code is deleted. Two ways to the same fact
stand side by side only while they are compared, and never decide both.

## 4. Consequences

* A new construct cannot be added without saying what it does to values.
* A new optimisation is a reader of facts that are there and confirmed.
* What was checked is what is written: checks and emitter read one form.
* A program accepted or refused today can be answered differently. Each such
  difference is decided by the specification, not by which side is newer.
* The emitter's move does not change the output: `lower-std` writes the same
  bytes before and after, except where the old bytes were the defect.
* While both ways are compared, `nikaia check` costs more.

## 5. What this does not decide

* The rules of the language for views, kept values and tasks. They stay as
  their records say.
* Clean-up code by a graph of jumps: Rust places the ends of values
  ([ADR-297](adr-297.md)), and `free` says where that is.
* An optimiser or code generator of our own
  ([#1235](https://github.com/Nikaia-Foundation/Nikaia/issues/1235)). It
  would read the steps.
* In which proof assistant the theorem of D9 is proved.
