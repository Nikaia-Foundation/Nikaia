# ADR-grammar-lowering-v2: A Grammar Is Expanded by the Compiler Into Functions Over `std`'s Own Parser Runtime, Guesses No Meaning, Has Its `@frame` Checked Once, and Is Made Fast Only Where a Measurement Says So

**Status:** Accepted
**Date:** November 19, 2026 (D2, D4, D5; the decisions themselves October 3 to October 20, 2026); December 31, 2026 (D1, D3, D6, D7)
**History:** the record this one replaces is archived in [`docs/history/adr`](../../history/adr/README.md); read it only for how the decision was reached
**Answers:** what a grammar is lowered to and which code runs it, what the
lowering refuses to do, where `@frame` is checked, what a fold's step calls is
written as, what a map lowers to, how generated code calls a runtime whose
rules may pause, and where a rule's code finds the shelf
([#433](https://github.com/Nikaia-Foundation/Nikaia/issues/433),
[#695](https://github.com/Nikaia-Foundation/Nikaia/issues/695),
[#904](https://github.com/Nikaia-Foundation/Nikaia/issues/904),
[#3931](https://github.com/Nikaia-Foundation/Nikaia/issues/3931),
[#5902](https://github.com/Nikaia-Foundation/Nikaia/issues/5902))
**Supersedes / Related:** replaces version 1 (D2, D4 and D5 keep their numbers
and their substance; D1 and D3 decided anew; D6 and D7 added);
[ADR-001](adr-001.md) D2 and D4 (the parser backend; Stage 0 is a transpiler);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (Rust only as a platform
primitive);
[ADR-013](adr-013.md) D2 (the fold adapter is a lookup in the program's
declarations); [ADR-300](adr-300.md) (errors reported against the `.nika`
line); [ADR-370](adr-370.md) D2 (an inlining hint written where a measurement
shows it); [ADR-grammar-parallel-v1](adr-grammar-parallel-v1.md) D1 (what
`@frame` declares and what is checked of it); Part I (a map's order is not
promised)

## 1. Question

**What does the lowering of a grammar write, whose code does the result run on,
what does it refuse to infer, and where may it depart from writing the program
name for name to make the parse fast?**

Stage 0 is a transpiler ([ADR-001](adr-001.md) D4), so every grammar reaches
the language below as generated Rust. Until December 2026 that Rust ran on
`winnow-grammar`, a Rust crate, which every program that parses then linked.
Without the answers the emitter could invent semantics where Nikaia and Rust
disagree about a name, check a frame twice with two verdicts that drift, and
leave a measured hot path to rustc's heuristics.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| `winnow-grammar`, the backend until version 1 | a `grammar! { … }` macro over parser values run with `.parse_next(input)`; `#[frame(boundary = …)]` checked by the macro | a second language for the runtime, whose code no Nikaia proof reads | its ADRs; [ADR-001](adr-001.md) D2 |
| The fast reference implementations of the one-billion-rows workload | hand-inlined hot paths; a map keyed by a name compared a word at a time | the speed lives in hand-written code nobody checks | D4, D5 |
| Rust's `HashMap<&str, V>` | `&str ==` always calls `memcmp` | 31.5 instructions a row for 1BRC's name (#695) | D5 |

What transfers: that crate's notation, its generator and its frame check, moved
into Nikaia (D1, D3). What does not: hand-written speed in user code; the compiler writes
the hint and the map where it measured a gain (D4, D5).

## 3. Options, weighed

| Option | Why it lost | See |
| :--- | :--- | :--- |
| Inferring accumulator threading from a step's shape | `acc.merged(m)` has the shape of `acc.record(m)` and would be mis-lowered | D2 |
| A second frame check, in the emitter | two verdicts drift; the provenance fix is spans | D3 |
| Keeping the Rust runtime beside the Nikaia one, for streams only | two runtimes to keep alike, and every program still links the crate | D1 |
| Patterns as values that are run later, as the crate had them | each is a type of its own that rustc has to build and inline; a call that takes the input runs at once and needs none | D1 |
| One form that may pause, driven to its end by code that cannot | a program runs as fast, 163 against 162 instructions on four nested combinators, but building the compiler took more than 11.7 GB of memory instead of 8.1 | D6 |
| The shelf inside the parse context | a rule's action changes the context while it holds text from the shelf | D7 |
| `#[inline]` on a fold step's callees | whether LLVM honoured it depended on how the codegen units were cut | D4 |
| Every function inlined | bloats the code and the build | D4 |
| A second map type only for text keys | a `Map[String, V]` given to a generic function would be a different Rust type, and rustc would refuse it | D5 |
| Keys stored inline in the slot | the views `keys()` and `drain` hand back could not outlive the map; no gain measured | D5 |

## 4. Decision

### D1 — The compiler expands a grammar into plain functions over `nikaia_std::parser_runtime`. *(Owner, 2026-12-19, [#3931](https://github.com/Nikaia-Foundation/Nikaia/issues/3931).)*

The lowering writes a grammar in the generator's notation, name for name with
the `.nika` file, and hands it to the generator, the Nikaia package
`parser_generator`, which the compiler links. The emitted Rust holds the
expansion: rustc expands no macro for a grammar. What the expansion calls is
the parser runtime, written in Nikaia in `packages/parser-generator/runtime/`
and built into `nikaia-std`; a program links no parser crate.

Each pattern becomes an expression with `input` in scope that is run where it
stands and gives a result or an error; a sequence is a block of such steps, and
a rule is a function. Only what the program can reach is written: the entry
that hands an item over while its text is held comes on request of the
generator's caller.

What the generator refuses is an error of the compiler, and what it warns of a
warning, at the rule or pattern its words name and else at the grammar's block.
The expansion keeps the place of each statement of an action and of each
label's binding; everything else of a rule is placed at the rule
([ADR-300](adr-300.md)). The generator's own locals are written `__wgl_…`, a
name no program writes, since a text has no hygiene to keep a label `i` apart
from them. A `grammar` item is never dropped silently.

### D2 — The lowering is syntactic, and never guesses a meaning.

Every action, every `init`/`step`/`merge` and every body is emitted as
written, name for name. Where Nikaia and Rust disagree about a name, the
emitted program fails to compile rather than the printer inventing semantics;
the failure is positioned on the `.nika` line ([ADR-300](adr-300.md)). An
accumulator is never threaded from the shape of a step's tail: a step that
calls a `&mut self` method returning nothing has its accumulator threaded by
the emitter, found by a lookup in the program's declarations
([ADR-013](adr-013.md) D2), and a step whose method returns a new accumulator
is left as written.

### D3 — `@frame` is handed on key for key, and its check lives once, in the generator.

`@frame(boundary: "\n")` reaches the generator as `#[frame(boundary = "\n")]`,
`unchecked` passes through, and the boundary keeps its escape text. The check
that a boundary cannot occur inside a frame lives once, in the generator (D1),
and the emitter does not repeat it: two implementations would drift, and the
harmful drift is one accepting what the other rejects.

### D4 — What a fold's step calls directly is written `#[inline(always)]`. *(The first case of [ADR-370](adr-370.md) D2.)*

The step is the loop body over the input, so it runs once per item, and what
it calls usually has that one call site. So a function or method a `fold`'s
or a `par_fold`'s step calls is written `#[inline(always)]`, found by name,
because the step's receiver is the accumulator, whose type this emitter does
not know (D2). Only here: every function inlined would bloat the code and the
build.

Measured on 1BRC: LLVM left `Summary::record` out of line, because hashbrown's
insert path makes it too big for its heuristic, and no profile setting changed
that (16 or 1 codegen unit, thin LTO: 319.1 instructions a row; fat LTO 317.0);
with the hint, 300.1, the same output
([#433](https://github.com/Nikaia-Foundation/Nikaia/issues/433)). `#[inline]`
alone was not enough: with rustc 1.97, at one unit `record` was inlined but
hashbrown's `entry` stayed a call, at sixteen the other way round, 274 against
231 instructions a row
([#695](https://github.com/Nikaia-Foundation/Nikaia/issues/695)); with
`always` the callee's one call site, the loop's, decides it and no heuristic
of the backend's does.

### D5 — A map is `std`'s own type over hashbrown's table; text keys are hashed and compared a word at a time.

Every Nikaia map lowers to one type of `std`'s own, built on
`hashbrown::HashTable`, with the hash and the equality `std` chooses per key
type. For a key that is text (a `&str` view or an owned `String`) both read the
key a word at a time through its pointer: the hash from its first one or two
words and its length, the equality word by word and then the tail, with no call
of `memcmp`. Which key type it is, is known when compiling (a type-id test the
optimiser removes), so one type serves every key and a map handed to a
generic function stays the same Rust type. Keys are not copied into the slot:
`keys()`, `drain` and a `Map[ref String, V]` hand back views that outlive the
map, and counting instructions shows no gain from an inline copy. A map's
order is not promised (Part I), so the order a different hash gives is no
change of meaning.

In 1BRC's plain program the name's `memcmp` cost 31.5 instructions a row and
its hash 27.1 (#695's attribution): Rust's `&str ==` always calls `memcmp`,
which hashbrown's map with a `&str` key cannot avoid.

### D6 — The runtime's functions that take a rule are written once and may pause; generated code that cannot pause calls their synchronous form.

A runtime function that calls a rule takes it as code that may pause and says
`sync(rule)`, so that one source serves a parse over text in memory and one
over a stream that waits. The compiler lowers it twice (ADR-288 D31): generated
code whose rules cannot pause calls `name__sync`, a plain function over plain
closures; an entry that reads from a stream that waits awaits the other form.

Driving the one form to its end at every call was tried first. It costs the
finished program nothing on a small rule (163 against 162 instructions with
callgrind on four nested combinators), but each call becomes a future of its
own with a driver around it, 12,516 drivers in the compiler's own grammars:
rustc needed more than 11.7 GB for the compiler crate and was stopped; with the
synchronous forms it needs 8.1 GB (measured on 2026-12-31).

### D7 — A rule's code that shelves text gets the shelf as a value of its own, beside the context.

`emit` changes the parse context, and shelved text has to stay readable while
it does. So an action that shelves is handed two values, the context and the
shelf, and lends the shelf for the step. Where a caller hands in the context,
the generator writes a type around it that has the runtime's context trait.

## 5. Consequences

* The emitter stays a printer (D1-D3): a name it cannot place is rustc's
  error, positioned on the `.nika` line by [ADR-300](adr-300.md)
  and worded in Rust's words - bearable because the lowering is name for name.
* A frame is checked once, by the generator; what Nikaia checks of what a frame
  reaches is [ADR-grammar-parallel-v1](adr-grammar-parallel-v1.md) D1.
* The lowering departs from name for name only where a measurement shows a
  gain and the output stays the same (D4, D5); what pays is the build, which
  inlines a fold step's callees.

* The parser runtime is Nikaia code: its checks are proved, its ledger is
  inferred, and a defect in it is fixed here (D1).
* The build feature `trace`, which printed each rule the Rust crate entered,
  is gone with the crate (D1).

## 6. What this does not decide

* What a fold's lambdas' *types* are, and whether the rule's declared type
  reaches the fold ([ADR-grammar-parallel-v1](adr-grammar-parallel-v1.md) D9;
  [ADR-023](adr-023.md)).
* Inlining hints outside a fold's step: [ADR-370](adr-370.md).
