# Libraries written in Nikaia

A language shows what it can carry when real libraries are written in it,
libraries that other programs depend on, that read input nobody has checked,
and that are measured against the best code in their field. These questions
ask whether a library written in Nikaia can be both safe and fast. Safe here
means that the compiler proves every index and every arithmetic operation in
the library stays inside its bounds, rather than checking it while the library
runs. Fast
means that the library is counted in instructions against a tuned library
written in Rust that does the same work.

The questions build on those about the prover and about performance with
safety, since a library is where both meet a real program. They are under
[open questions about the prover](../prover/), which also explains the two
bars under each question, and [performance with safety](../performance/).

## The yaml package, the first case study

The first library is the official
[`yaml` package](https://github.com/Nikaia-Foundation/Nikaia/tree/main/packages/yaml)
([#928](https://github.com/Nikaia-Foundation/Nikaia/issues/928),
[ADR-yaml-1](/docs/specification/adr/adr-yaml-1.html)). It reads YAML text
into a tree of nodes that point into the input rather than copy it, each with
the place in the text it came from, and it applies limits on depth and size by
default. Its parser is a `grammar`, part of the language itself
([ADR-grammar-syntax-v1](/docs/specification/adr/adr-grammar-syntax-v1.html)). YAML suits the question
well, because its rules depend on indentation and context, its input often
comes from outside the program, and there is a tuned parser to measure
against, `saphyr-parser`.

## Where the yaml package stands today

The package passes all 402 cases of the yaml-test-suite, which it carries in
its own tests. Every index in its source is proved, and of its 101 arithmetic
operations 77 are proved and the other 24 are justified by a named bound.

The [benchmark](https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/yaml/README.md)
counts instructions with callgrind, with overflow checks on and off, against
`saphyr-parser`, `unsafe-libyaml`, `saphyr::Yaml` and `serde_yaml`, and checks
that every program prints the same output byte for byte. Its README holds the
current table, the commit it was counted at, the method and the causes still
open; this page does not copy its figures, so that they cannot fall behind.
In short, the events are now within 1.5 times the instructions of
`saphyr-parser` on four of its five inputs and need fewer than it on long
scalars, and the tree and the typed reading are close to their Rust
counterparts on the large input.

We expect the package to reach `saphyr-parser`, and in the end to need fewer
instructions than it. That is a hypothesis these questions test. The present
target is at most 1.5 times `saphyr-parser` on the events
([#1548](https://github.com/Nikaia-Foundation/Nikaia/issues/1548)).

## The questions

### Is every bound check in the yaml package proved?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 70 % of the estimated whole, 20 % held back for what is not yet known"><span class="rq-known" style="width: 80%"><span class="rq-done" style="width: 88%"></span></span><span class="rq-unknown" style="width: 20%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence for a positive answer"><span class="rq-conf-pos" style="width: 25%"></span></div></div>
<p class="rq-note">All 66 indexes in the package's source are proved, and 77 of its 101 arithmetic operations. The other 24 are justified by a named bound, such as a count of nodes or an offset into the input, and still carry their check. A package test prints these figures, so a change that loses a proof shows up there.</p>
</div>

The prover went through the package and proved every index without anything
written for it ([#1516](https://github.com/Nikaia-Foundation/Nikaia/issues/1516)).
The operations it does not prove yet are listed one by one in the package's
`bounds` test, each with the bound that keeps it safe. Several of them wait on
the prover following a value through a call's result into one of its fields,
and on counters that only rise
([#1557](https://github.com/Nikaia-Foundation/Nikaia/issues/1557)). The
question is whether all of them can be proved, so that the whole library runs
without a check on any index or operation, and how much of that the prover
does on its own. A proved check is left out only where a build asks for it
([ADR-prover-checks-v1](/docs/specification/adr/adr-prover-checks-v1.html)), so the figures above say
what can be left out, not what a default build leaves out.

### How close does the yaml package come to the speed of saphyr-parser?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 50 % of the estimated whole, 30 % held back for what is not yet known"><span class="rq-known" style="width: 70%"><span class="rq-done" style="width: 72%"></span></span><span class="rq-unknown" style="width: 30%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence for a positive answer"><span class="rq-conf-pos" style="width: 20%"></span></div></div>
<p class="rq-note">The benchmark is built and most of the causes it found are fixed. With checks off, the events are within 1.5 times the instructions of saphyr-parser on four of the five inputs and below it on long scalars; the test suite is still further behind. The <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/yaml/README.md">README</a> has the figures.</p>
</div>

The benchmark compares the package's events with `saphyr-parser` and with
`unsafe-libyaml`, its tree with `saphyr::Yaml` and `serde_yaml::Value`, and its
typed reading with `serde_yaml::from_str`, on five inputs. The
[README](https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/yaml/README.md)
gives the instructions per input and program, checks on and off, and the
ratio to the fastest Rust program; this section only follows the trend.

Since the benchmark was first built the gap has narrowed step by step, and the
README traces each step to a cause found with `callgrind_annotate`. Events are
no longer copied at every level of nesting, properties are read once, a rule's
values are lent instead of cloned
([ADR-grammar-actions-v1](/docs/specification/adr/adr-grammar-actions-v1.html) D7,
[#1560](https://github.com/Nikaia-Foundation/Nikaia/issues/1560)), quoted
scalars are read with one byte search, and a plain scalar's run is scanned
byte by byte instead of decoded one character at a time
([#3193](https://github.com/Nikaia-Foundation/Nikaia/issues/3193)). The causes
still open are in the README; the largest is the number of steps the grammar
takes for each plain scalar. The question is how far the gap closes once
these are built, and whether the hypothesis holds that the package can reach
`saphyr-parser` and pass it
([#1548](https://github.com/Nikaia-Foundation/Nikaia/issues/1548)).

### Does the compiler show where to optimise?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 5 % of the estimated whole, 30 % held back for what is not yet known"><span class="rq-known" style="width: 70%"><span class="rq-done" style="width: 7%"></span></span><span class="rq-unknown" style="width: 30%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence neither way yet"><span class="rq-conf-pos" style="width: 0%"></span></div></div>
<p class="rq-note">A warning on a clone that copies nothing new is being built. Nothing has been measured yet.</p>
</div>

The causes above were found by reading callgrind's profile. A compiler that
knows which values a function keeps and which it only reads could point to
many of them while the code is written. The first such warning marks a
`.clone()` that copies nothing the program needs
([#1318](https://github.com/Nikaia-Foundation/Nikaia/issues/1318)). Once it is
built, it will be run on the package and its warnings set against the
callgrind profile, sorted into hot spots it names, hot spots it misses, and
warnings on code that hardly runs.

Some costs come from the lowering and not from anything the source writes,
such as the clone of a grammar rule's values at each call
([ADR-grammar-actions-v1](/docs/specification/adr/adr-grammar-actions-v1.html) D7,
[#1560](https://github.com/Nikaia-Foundation/Nikaia/issues/1560)). A warning on
the source cannot see these, so they form a class of their own, found in the
profile and fixed in the compiler. The question is how much of the work of
optimising a library the compiler can take on by naming where it goes.

### Can a grammar be the yaml package's parser?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 60 % of the estimated whole, 25 % held back for what is not yet known"><span class="rq-known" style="width: 75%"><span class="rq-done" style="width: 80%"></span></span><span class="rq-unknown" style="width: 25%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence for a positive answer"><span class="rq-conf-pos" style="width: 20%"></span></div></div>
<p class="rq-note">The package's parser is one grammar that builds the tree, and it passes all 402 cases of the yaml-test-suite. Its event program is 418 tokens against 616 for the one over saphyr-parser. Rules that take values, with bounds and guards, are built; lending those values instead of cloning them is decided and waits on its build.</p>
</div>

The package's parser is one `grammar` that reads the text and builds the
tree ([ADR-yaml-1](/docs/specification/adr/adr-yaml-1.html)
D3), and a grammar is part of the language
([ADR-grammar-syntax-v1](/docs/specification/adr/adr-grammar-syntax-v1.html)). YAML needs rules that take
values, such as the current indentation, and guards that decide which rule
applies, which
[ADR-grammar-syntax-v1](/docs/specification/adr/adr-grammar-syntax-v1.html)
adds. Writing the package found defects in the grammar engine, which are filed
for the compiler, among them
[#1561](https://github.com/Nikaia-Foundation/Nikaia/issues/1561). The question
is whether a grammar written in the language can express a format as
demanding as YAML in full, and run as fast as a parser written by hand.

### Can the yaml package keep comments and layout when it writes a file back?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 5 % of the estimated whole, 30 % held back for what is not yet known"><span class="rq-known" style="width: 70%"><span class="rq-done" style="width: 7%"></span></span><span class="rq-unknown" style="width: 30%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence neither way yet"><span class="rq-conf-pos" style="width: 0%"></span></div></div>
<p class="rq-note">Every node already carries where in the text it came from. Comments, and the layout between nodes, are not yet in the tree.</p>
</div>

A configuration file that a program changes and writes back should keep the
comments, the order and the indentation its author gave it. The package's
plan has this as a later stage, which needs a tree that carries comments and
the place of every token
([ADR-yaml-1](/docs/specification/adr/adr-yaml-1.html) D10). Reading the text
and writing it back unchanged, comments and layout included, is
[#1518](https://github.com/Nikaia-Foundation/Nikaia/issues/1518), which also
lets the events be read straight from the parse. The question is whether one
tree can serve both fast reading and faithful editing, or whether the two pull
it apart.

### Does the yaml package feel familiar to people who know the YAML libraries of Rust?

<div class="rq-bars">
<div class="rq-row"><span>Built</span><div class="rq-build" role="img" aria-label="Built: about 70 % of the estimated whole, 25 % held back for what is not yet known"><span class="rq-known" style="width: 75%"><span class="rq-done" style="width: 93%"></span></span><span class="rq-unknown" style="width: 25%"></span></div></div>
<div class="rq-row"><span>Evidence</span><div class="rq-conf" role="img" aria-label="Evidence for a positive answer"><span class="rq-conf-pos" style="width: 15%"></span></div></div>
<p class="rq-note">The facade reads and writes with serde_yaml 0.9's functions and types. Of serde_yaml's own tests that the package runs, 96 pass and 2 do not yet. Typed reading takes 1.50 times the instructions of serde_yaml::from_str on the large input.</p>
</div>

A Rust program can use the package as a Rust library
([ADR-393](/docs/specification/adr/adr-393.html)), and the package offers it
the functions and types of `serde_yaml` 0.9, so that a program that uses
`serde_yaml` can switch to it and keep its calls. The facade reads with
`from_str`, `from_reader`, `Value` and `Deserializer`, and writes with
`to_string`, `to_writer` and `Serializer`
([#1515](https://github.com/Nikaia-Foundation/Nikaia/issues/1515)). It is
written in Rust over the package's own events and writer, and parts of it are
`serde_yaml`'s code, used under its licence. Its output matches `serde_yaml`'s
byte for byte on the writing tests. The question is whether a library written
in Nikaia can take the place of an established one without its users noticing
anything but the safety it brings, and what the facade costs in instructions
once the parser underneath is as fast as it can be.

## Ideas the yaml package rests on

| Idea | Recorded in |
| :--- | :--- |
| The official yaml package: one grammar builds the tree, nodes point into the input, limits on by default | [ADR-yaml-1](/docs/specification/adr/adr-yaml-1.html) |
| A grammar is part of the language | [ADR-grammar-syntax-v1](/docs/specification/adr/adr-grammar-syntax-v1.html) |
| A grammar's rules take values, with bounds and guards, and the values are lent rather than cloned | [ADR-grammar-syntax-v1](/docs/specification/adr/adr-grammar-syntax-v1.html), [ADR-grammar-actions-v1](/docs/specification/adr/adr-grammar-actions-v1.html) |
| A package becomes a Rust library, and hand-written Rust can sit over it | [ADR-393](/docs/specification/adr/adr-393.html) |
| A check is dropped only where a proof shows it cannot fail, and dropping is asked for | [ADR-prover-checks-v1](/docs/specification/adr/adr-prover-checks-v1.html) |
| Performance is counted in instructions against tuned Rust and not timed | [measuring](/docs/measuring.html) |
