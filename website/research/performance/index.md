# Open questions about performance with safety

For now, Nikaia keeps an index or overflow check wherever the compiler has
not proved that the check cannot fail, and removes a proved check unless the
build says `keep` ([ADR-prover-checks-v2](/docs/specification/adr/adr-prover-checks-v2.html)). A proof can do more
than remove a check. A loop without a check on each step can be vectorised, a
sum that cannot overflow can be split across vector lanes, and a number whose
range is known can be held in a narrower type. These questions ask how far
proofs carry a program towards the speed of the fastest code while it stays
safe, what it takes to trust a proof enough to act on it, and what a compiler
built around such facts can do in compile time and run time.

They build on the questions about the prover, since a fact the prover cannot
show is a fact no optimisation can use. Those are under
[open questions about the prover](../prover/), which also explains the two
bars under each question.

## Where safe and fast code stands today

The [1BRC study](/fast/against-tuned-rust.html) counts Nikaia's programs for
the One Billion Row Challenge against Rust written by people and by an AI
assistant, in instructions per row on `x86-64`. Its hand-tuned program
`fast.nika`, with no `unsafe` in its source, needs fewer instructions than
the fastest Rust a person wrote. These are counts for one program on one
machine level, and they rest on trusting the proofs: a check the compiler
proved is left out. The study gives the table, the results and the open
items, the
[README](https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/README.md)
the full method, and the tables below the count of each day.

The [Benchmarks Game bench](https://github.com/Nikaia-Foundation/Nikaia/tree/main/benches/game)
counts seven programs of the Computer Language Benchmarks Game, each written
for speed on both sides, and the `json` package against `serde_json`, again
in instructions. A safe program has no `unsafe` in its own source: Nikaia's
default build drops only the checks the compiler proves (ADR-prover-checks-v2
D11). An unsafe program may use `unsafe`, in Nikaia an `assume` that lets
the build drop a check it could not prove. So each problem has two rows:
safe Nikaia against the fastest Rust entry published with no `unsafe`, and
unsafe Nikaia against the fastest entry published (for k-nucleotide the
fastest that links no unmaintained crate). Where Nikaia needs no `unsafe`,
both rows count the same safe program. The table below gives each
program's tokens and `unsafe` blocks; the bench's README gives the method
and the commit whose lock the Rust was built with.

A workflow counts the same programs once a day on the newest tested state,
under callgrind on `x86-64-v3`, and the chart and the tables below show those
counts. A ratio is a Nikaia program's instructions divided by those of the
Rust program it is counted against, so lower is better: below 1, set on green
in the tables, the Nikaia program does less work, and above 1, set on red, it
does more. The Benchmarks Game rows count as above, the YAML rows against the
fastest Rust YAML library on the same input, the 1BRC rows against the
fastest Rust program at the same codegen setting and the solver against z3
and cvc5, as each table says. The YAML and json tables say whether each
library's own source uses `unsafe`, and the 1BRC table whether each program
is safe or unsafe.

The chart has a small panel for each problem. Each line is a Nikaia
program's CPU instructions as a multiple of the Rust program's, so lower is
better: below 1×, Nikaia gets by with fewer instructions than Rust. The scale
doubles at each line and spans that panel's ratios, the line at 1× is marked
"as many instructions as Rust", and the newest ratio is written at the end of
each line. For the
Benchmarks Game the dashed line is the safe row and the solid one the unsafe
row; for YAML they are overflow checks on and off, for 1BRC one and 16
codegen units.

<!-- bench-history -->

## The questions

### Can safe code reach the speed of the fastest unsafe code?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 35 % of the estimated whole, 25 % held back for what is not yet known"><span class="rq-known" style="width: 75%"><span class="rq-done" style="width: 47%"></span></span><span class="rq-unknown" style="width: 25%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence for a positive answer"><span class="rq-conf-pos" style="width: 20%"></span></div></div>
<p class="rq-note">The proofs, the setting that writes a proved index or operation without its check, and part of the vector API are built. In the <a href="/fast/against-tuned-rust.html">1BRC study</a> one program, <code>fast.nika</code>, with no <code>unsafe</code> in its source, needs fewer instructions a row than the fastest Rust by a person.</p>
</div>

The study's programs show where the time goes. In `fast.nika` the checks the
compiler has proved account for about a third of its instructions a row. The rest of the gap to `fast-unsafe.nika`, which believes its claims
about the input instead of checking them, is what the prover still has to
learn, among it the sums and counts of every slot proved over the whole fold
([#770](https://github.com/Nikaia-Foundation/Nikaia/issues/770)). The question is whether this holds beyond one benchmark,
whether programs written plainly and the compiler's own code reach the same
league once their checks are proved, and how much of a program's speed comes
from proofs, from the language's other guarantees, and from the backend.

### Should the compiler drop a check because a proof says it cannot fail, and how does a proof earn that trust?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 20 % of the estimated whole, 30 % held back for what is not yet known"><span class="rq-known" style="width: 70%"><span class="rq-done" style="width: 29%"></span></span><span class="rq-unknown" style="width: 30%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence neither way yet"><span class="rq-conf-pos" style="width: 0%"></span></div></div>
<p class="rq-note">Proved checks are dropped by default, and a build can keep every one. Certificates checked before a proof is used, the solver's answers compared with z3's and cvc5's, and a daily run of the test suite with every proved check kept, are built. A second, independent check of the proved facts on the emitted Rust with Kani is decided and tried by hand, not built. Whether the default is safe is not shown yet; each of these steps adds evidence.</p>
</div>

A proof is checked by its certificate before it is used, but the certificate
covers the solver's arithmetic and not whether the question the compiler
asked says what the program does. A defect there, or in the lowering, would
turn a program that stops cleanly at a failed check into one that reads past
the end of a list. Dropping proved checks is nonetheless the default
([ADR-prover-checks-v2](/docs/specification/adr/adr-prover-checks-v2.html)
D11): no check that is not proved is dropped, and a build can keep every check
with `checks = "proven-bounds-checks:keep,proven-overflow-checks:keep"`. At `keep` every
proved check is kept, and one that fails names the proof as wrong (D14). Whether that
default is safe stays an open question.

The question is what shows it, and the answer is built up step by step. Each
step checks one layer with something that does not come from the same code,
adds evidence and can be measured.

The solver is compared with z3 and cvc5: on 1,097 public SMT-LIB problems no
solver gave a wrong answer or disagreed with another, and a separate
pipeline fuzzes our solver against z3
([#1989](https://github.com/Nikaia-Foundation/Nikaia/issues/1989); the
figures are on the [prover page](/research/prover/#against-z3-and-cvc5)).

The step decided most recently checks the facts where they are used: on the
Rust the compiler emits, with the model checker
[Kani](https://model-checking.github.io/kani/)
([ADR-proof-kani-v1](/docs/specification/adr/adr-proof-kani-v1.html)). In a
mode of its own the emitter writes each fact the prover used as a Kani
contract beside the code it is about, a loop invariant at its loop and a
precondition and a frame at its function, and Kani checks them. A fact is
something Kani has to show, not something it may assume, so a wrong
question, a defect in the lowering or a fact that holds in the prover and not
in the Rust each shows up as a failed contract, which is counted as a defect
of the prover. Kani reads the Rust before LLVM, which is the code that ships,
so the chain runs from the dropped check to the code that lost it. The mode
holds for every lowering, the compiler's own included. Beside it, once a
day when `main` changed, the whole test suite runs with its programs built
at `keep`, where every check the prover proved is kept and one that fails
names the proof as wrong. Both run beside the CI and never in front of it,
because Kani needs minutes per crate. A probe by hand showed that Kani accepts loop contracts on the Rust
the compiler writes
([#2720](https://github.com/Nikaia-Foundation/Nikaia/issues/2720)); the
switch in the emitter
([#2721](https://github.com/Nikaia-Foundation/Nikaia/issues/2721)), the
invariants and contracts from the prover
([#2724](https://github.com/Nikaia-Foundation/Nikaia/issues/2724),
[#2725](https://github.com/Nikaia-Foundation/Nikaia/issues/2725)) and the
Kani run itself
([#2727](https://github.com/Nikaia-Foundation/Nikaia/issues/2727)) are not
built yet; the daily run of the suite at `keep`
([#2726](https://github.com/Nikaia-Foundation/Nikaia/issues/2726)) is. Its limits, such as loops without an invariant that Kani can only
unroll to a bound, are listed in
[formal verification](/docs/formal-verification.html), section 7.

The certificate checker itself can be proved free of run-time errors
([#1104](https://github.com/Nikaia-Foundation/Nikaia/issues/1104)). Every proof can also be checked by a checker this
project did not write, through the Alethe export
([ADR-270](/docs/specification/adr/adr-270.html) D6, D8). The same program can be built with and
without the checks and compared on the whole test suite and on generated
inputs. Further off are a check per build that the question asked matches
the program, and a formal meaning of the language to check it against
([formal verification](/docs/formal-verification.html), items 9 to 14). The
measure is how many defects each step finds, and which steps together leave
no known way for a wrong proof to reach a program.

### Which proofs does each optimisation need?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 25 % of the estimated whole, 30 % held back for what is not yet known"><span class="rq-known" style="width: 70%"><span class="rq-done" style="width: 36%"></span></span><span class="rq-unknown" style="width: 30%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence for a positive answer"><span class="rq-conf-pos" style="width: 10%"></span></div></div>
<p class="rq-note">Dropping a proved index or overflow check is built. In the <a href="/fast/against-tuned-rust.html">1BRC study</a> the proved checks are about a third of <code>fast.nika</code>'s instructions a row, and in the solver's kernels most of the gap to hand-written Rust was the conversion of an index the prover can show is not negative.</p>
</div>

Several optimisations wait for a fact before they are allowed. A loop with a
check on every step has a way out on every step, which usually keeps it from
being vectorised. A sum may be split across vector lanes only when it cannot
overflow. A number proved to stay in a smaller range can be held in a
narrower type, so twice as many fit in a vector register. Two lists that
cannot overlap let reads and writes be reordered, and in Nikaia that fact
comes from the language rather than the prover, because a function declares
what it keeps and changes and a value may not change while a view of it is
in use ([ADR-views-v5](/docs/specification/adr/adr-views-v5.html)). Bounds on a loop let checks move
out of it ([ADR-prover-loops-v1](/docs/specification/adr/adr-prover-loops-v1.html)). In the solver's own kernels,
converting an index with a check for a negative value cost the big-number
kernel a factor of 3.3 against hand-written Rust
([solver workload](/docs/solver-workload.html), section 8).

The question is which facts open which optimisations, how much each one is
worth, and so which of the prover's open questions matter most for speed.

### Can Nikaia's own optimiser over a fast backend beat every combination of existing optimisers and backends?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 2 % of the estimated whole, 35 % held back for what is not yet known"><span class="rq-known" style="width: 65%"><span class="rq-done" style="width: 3%"></span></span><span class="rq-unknown" style="width: 35%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence neither way yet"><span class="rq-conf-pos" style="width: 0%"></span></div></div>
<p class="rq-note">Nothing is built yet, and the first step is to measure where each combination stands. There is no evidence yet.</p>
</div>

Today the compiler writes Rust, and `rustc` with LLVM turns it into machine
code. LLVM spends much of its time finding out facts again that the compiler
already has as proofs, such as whether an index is in range, whether two
references overlap, whether a call touches anything and whether an addition
can overflow. A backend such as Cranelift is fast because it optimises
little, so whatever the compiler hands it, it gains in full. The idea in
[#1235](https://github.com/Nikaia-Foundation/Nikaia/issues/1235), filed for the future, is that the optimisations that matter
are done once, by Nikaia's own optimiser, from facts it already has, and a
fast backend writes the machine code. The aim is to be faster in compile time
and in run time than Nikaia over LLVM, Rust over LLVM and Rust over
Cranelift.

The hardest part is run time against Nikaia over LLVM, which would get the
same facts and still add its own passes, such as inlining, vectorisation and
loop transformations. Beating it means covering those and adding what only
Nikaia can know, such as merging calls of pure functions or fusing chains
whose steps are proved independent. The first steps are measurements of
where each combination stands today and of how much of `rustc`'s time the
bodies of Nikaia's functions cost.

## Ideas the performance work rests on

| Idea | Recorded in |
| :--- | :--- |
| A check is removed only where a proof shows it cannot fail, by default, unless the build says `keep` | [ADR-prover-checks-v2](/docs/specification/adr/adr-prover-checks-v2.html) |
| Every proof is checked by a certificate, and Alethe lets a checker from outside check it too | [ADR-270](/docs/specification/adr/adr-270.html) D5, D6 |
| Kani checks the proved facts as contracts on the emitted Rust, beside the CI, and a failure is a prover defect | [ADR-proof-kani-v1](/docs/specification/adr/adr-proof-kani-v1.html) |
| A claim about the input may be believed with `assume`, visibly, and is checked in the default build | [ADR-376](/docs/specification/adr/adr-376.html) |
| A function declares what it keeps and changes, and a value does not change under a view | [ADR-views-v5](/docs/specification/adr/adr-views-v5.html) |
| Performance is counted in instructions against tuned Rust and not timed | [measuring](/docs/measuring.html) |
| Our own optimiser from the facts we have, and a fast backend behind it | [#1235](https://github.com/Nikaia-Foundation/Nikaia/issues/1235) |
