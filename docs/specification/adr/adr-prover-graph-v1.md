# ADR-prover-graph-v1: The Prover Works on One Graph of the Package, Where a Place Only Narrows and Each Narrowing Wakes Its Readers

**Status:** Accepted; D4 amended by D4a (owner, December 27, 2026, [#5323](https://github.com/Nikaia-Foundation/Nikaia/issues/5323))
**Date:** December 18, 2026 (the owner's direction of the same day; the rest decided by the supervisor of the prover lane as following from it)
**Answers:** [#4012](https://github.com/Nikaia-Foundation/Nikaia/issues/4012)
(a new way to gather the facts, to prove more and faster); the owner's
question whether one file may be the limit of what a proof reaches;
[#1123](https://github.com/Nikaia-Foundation/Nikaia/issues/1123) for the
prover (its hidden per-thread state becomes data, option D)
**Supersedes / Related:** changes how the facts of
[ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) are found, not
which facts they are: its rounds (D11 *Widened*, #3386) and the per-file
waves give way to D3 here;
[ADR-prover-walk-v1](adr-prover-walk-v1.md) (the walk of one body, which
becomes D1's fact program; its D7 cap stays, §6);
[ADR-prover-loops-v1](adr-prover-loops-v1.md) D16 (the lowering takes the
check's proofs), D19 (a kept walk and its version);
[ADR-270](adr-270.md) D12, D19-D22 (the solver's fast paths, `nikaia.proofs`);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (what the driver may keep in Rust);
[ADR-294](adr-294.md) (self-hosting)

## 1. Question

The bounds prover proves a function by walking its body forward with the
linear facts that hold at each point. What it knows about a name made
elsewhere (a parameter, a field, a list's length or elements, a call's
result) comes from six guess-and-check loops with round limits (the rules of
a type, the bounds of fields, of returns, of parameters, derived
preconditions, loop invariants), run in waves, one file at a time
(`panics.rs::infer`). Two measurements over `packages/logic` say where this
stands.

Where the time goes (#4013, `check --bounds src/sv_simplex.nika`, cold,
callgrind): 203.48 G instructions in all. The solver (`sv_ask`) takes 0.54 G,
0.27 %. The walks that find facts of returns and fields take 91 G (71 G and
20 G); the second walk for the lowering 52 G; the normal form and key of a
question 21 G; picking the nearest facts 15 G; the shape key 10 G. Of 319,604
questions, 65,515 were obvious, 96,380 answered by the shape key, 14,058 by an
answer, 143,651 handed on; of those the book answered 72,000 and left 79,452
unsearched, because a book was open. Fourier-Motzkin decided 72 of the 515
searched, the engine got 443 and found 3.

What stays open (#4014, a census of every goal): 1272 proved, 800 open. 395
of the open ones lack a fact about a name made elsewhere (a length 218, a
parameter 74, a field 65, an element 23, a call's result 7, other 24); 405
know every name they use and are open all the same (the cap on facts, a goal
asked whole, a nonlinear term, or not so).

So the prover is slow where it walks the same bodies again and prepares the
same questions again, not where it searches; and half of what it leaves open
is a fact that exists in another function or file and does not reach the
site. The owner's direction (2026-12-18): a package is one graph, a proof in
one place can narrow something that lets another place be proved, and the
work, on several threads, must know where to look again whenever something
narrows. The aims are to prove almost everything and to be very fast. A
result that differs between runs at an edge, or proves more with a book than
without, is acceptable.

## 2. How others do it

Abstract interpreters over a whole program (Astrée, IKOS, Infer's
Pulse/InferBO) keep one abstract value per program point or per summary and
re-run a procedure when a summary it reads changes; a worklist ordered by the
call graph's components, widening on cycles. Datalog-based analyses (Doop,
Soufflé, rustc's Polonius) state facts as relations and derive to a fixed
point incrementally, re-running only rules whose inputs changed. Houdini
(ESC/Java) settles candidate annotations by removing each that fails and
re-checking what used it. Liquid Haskell and Flux infer refinements by the
same removal over a set of candidates drawn from the program. Salsa (rust-
analyzer) keys every query by its inputs and recomputes only on a changed
input. This ADR takes the worklist of the first, the incremental re-run of the
second, Houdini's removal for relations, and Salsa's keys for the fact
programs.

## 3. Decision

### D1 — A function's walk is compiled once into a fact program with ports, keyed by its content.

The walk of a body (ADR-prover-walk-v1) is split. What does not depend on
any other function (the lets, conditions, assignments, lengths, the goals and
the points they stand at) is built once into a **fact program**: the body's
facts and goals in the solver's normal form, with the names made elsewhere
left as **ports**: an input port per parameter, per field read, per length
and element read, per call's result; an output port per result, per field
written, per length changed, per call's argument. A fact program is keyed by
the content it was built from (the body, its types, the contracts it reads),
not by the file or the compiler; it is kept as a walk is (ADR-prover-loops-v1
D19, under the same version `x.y`). Running a fact program means binding its
input ports to what is known about them and reading off its output ports and
the goals it now proves; it does not walk the body again.

The normal form, the key and the shape of every question (31 G of the 203 G)
are computed once, when the fact program is built, not each time a fact
arrives.

### D1a — What the walk computes, not asks, stays the walk; what is compiled is what it read (supervisor, December 19, 2026, #4212).

A body's results are not only answers of the solver: the kinds of
ADR-prover-found-facts-v1's found returns (the bounds below a length, the
relations to arguments, the lengths, the interval of a whole number) and
the fields' ranges are interval and end-list arithmetic the walk does on
its path, and a port's value enters it as a fact the walk goes on from: a
callee's narrower range closes a branch and changes what is asked after
it. A symbolic form of that arithmetic, with the ports as its leaves,
would have to carry the paths, and would be the walk again. So for these
outputs the **walk itself is the fact program**, and what D1 compiles once
is its **reads**: each walk records the places it read, each at the
grain it read it (one kind of a callee's found return, one field's place,
one rule), and its outputs are kept under that record. A body is walked
again only when a place in its record narrowed (D3's wake); the questions
of the walk again hit the kept answers (#4140), so a walk again costs its
own arithmetic, not the solver's. A symbolic form for one kind is decided
only if, once this is built, the walks again of bodies whose reads did
change still carry most of the cost (the measure of #4013).

### D2 — The package is one graph of places, joined by the ports.

A **place** is a thing a fact can be about across functions: a parameter of a
function, its result, a field of a type (its value, a list field's length, its
elements, as ADR-prover-found-facts-v1 D2-D7 name them), a call's result at a
site. Each port of a fact program is joined to its place: a call joins the
caller's argument ports to the callee's parameter places and the callee's
result place to the caller's result port; a field write and a field read join
to the field's place. The graph spans the package, every file in it; what
another package publishes reaches it as fixed places (ADR-contracts-v1 D14: only what
is written is a contract). The graph is built from the fact programs' ports,
without walking a body.

### D3 — A place only narrows; a narrowed place wakes the fact programs that read it.

Every place starts at its type's range, which holds. A fact program is run
with what its input places hold now; what it derives for an output place is
met with that place's value, so a place only narrows: the value of a
parameter or a field written from several sites is the join of what each site
derives, over every site, and it is replaced only by something narrower. Each
value a place takes holds for every run of the program: it is computed from
values that hold, so a reader that sees a value older than the newest is
still right, only less precise. When a place narrows, the fact programs that
read it are put back on the worklist. The worklist is shared by threads, a
place is written by whoever narrows it, and the order in which programs run
changes how fast the places narrow, never whether what they say holds.

On a cycle (a recursive call, a field written from itself) the values narrow
from the type's range downwards, each step sound, so the work may stop at any
point; a place that has narrowed a fixed number of times is held where it is.
This replaces the six rounds and their limits, and the per-file waves.

### D4 — A relation between places is a candidate, settled by removal.

What one place says alone is an interval and the facts of
ADR-prover-found-facts-v1 D15 (a linear term of one length). A relation
between places (a derived precondition such as `i < v.len()`, a call's result
against its arguments, found-facts D8 and D11) is a **candidate**: proposed
from the goals and facts of the fact programs, assumed while it stands, and
removed when a site that must establish it does not. Every fact derived with a
candidate carries it; removing a candidate puts back on the worklist exactly
the programs whose facts carried it. Candidates are only removed, so they
settle; the result is read only after they have, since a candidate that stands
mid-way may still go.

### D4a — A derived precondition stays the callee's, and the caller proves or checks it; the proof runs leaves first (owner, December 27, 2026, #5323).

*Amends D4 for derived preconditions. D4 removed such a candidate when a call
did not establish it and woke again the programs that carried it, so the
callee's proof depended on its callers and was settled from both ends.*

A derived precondition (a relation over a function's parameters that its own
sites need, such as `i < v.len()` for an index, carried back to the entry as
ADR-contracts-v1 D4 computes one) is the **callee's**: the function is proved once,
under it, and that proof is not taken back. The precondition moves to each
caller, and is a claim of the program at the call, as a published one is
(ADR-contracts-v1 D16): a call that establishes it is free; one that does not checks it
where it stands, at run time. A later build may refuse such a call instead
(`NK1300`, ADR-contracts-v1 D29); that is decided with the setting, not here.

So no call removes the candidate and nothing is woken downwards: what a
function's proof needs flows only up, from the callee to its callers. The
worklist of D3 then runs over the call graph's strongly connected components,
**leaves first** (§2: Astrée, IKOS, Infer): a component is proved once its
callees have settled, with their found returns and their preconditions read
as its ports' places; only within a component (a recursion) do the places
narrow as D3 says. A function, not a file, is the unit of the work.

A `pub` function's derived precondition is its contract for other packages,
and is written down: the ledger publishes it under `requires`, with `from`
naming the site it was carried back from (ADR-contracts-v1 D14), and a call from
another package proves it or checks it at the call (ADR-contracts-v1 D16). The
function stays proved under it, since a package reaches it only through such
a call. A way in that no call of Nikaia guards (a `pub extern fn` that C
calls, a function the Rust host calls, one taken as a value) is another kind
of interface, published and treated apart (ADR-contracts-v1 D16: refused for now; a
wrapper that checks the precondition before the body is a later form, not
decided here).

The relations of D4 that are not preconditions (a call's result against its
arguments, found-facts D8 and D11) are found returns and stay as D4 says;
they flow up as well, and are read by callers only after their component has
settled.

### D5 — A site's question is asked once, against the settled places; the lowering reads the same answer.

A goal of a fact program is asked when its places have settled, with the
facts of its body and what its ports' places say (each port a fact, as a
local's are). The answer is the site's for the check and for the lowering:
the lowering does not walk the body again (52 G of the 203 G), it reads the
site's answer (ADR-prover-loops-v1 D16). A question the lowering asks that the
check does not is a goal of the fact program too.

### D5a — Until D5, a body's sites are asked in one walk, and only what the book leaves open is searched (supervisor, 2026-12-21, #4542).

Until the fact programs of D5 stand, a body's site goals are asked in one
walk per body after the worklist settles (`bp_walk_adopted` →
`bounds_aggressive`). The cheap tier and the book answer first (D6). The walk
with the book alone is adopted where the book holds its trace (ADR-270 D19 as
amended on 2026-11-30). Where it is not adopted, what the book left open is
then searched once, each key once, and the entries are written
(`proofs_search_left`). Where no search proved one, that walk is the path a
searching walk takes: it is kept as that walk, with its trace written, and the
body is not walked a second time. Only where a search proved one, or a miss's
normal form is no longer held, is the body walked again searching, and that
walk reads what was found. The check's report and the lowering read that one
answer. Kept answers are keyed by the body's content and its read record
(D1a). A site whose answer changes between this form and a searching walk is
a finding.

The decision called for a single searching walk in place of the pair. That
form gave the same answers on `packages/logic` `sv_simplex.nika` from no
book, but it searched 20,969 questions where today's walk searches 400. The
walk with the book alone dropped its guesses' questions unsearched, and a
searching walk searched them (#4044). So the open questions are searched only
after the walk that kept the path. In #4013's measurement that walk was
adopted for all 3,830 bodies of a cold `sv_simplex.nika` check: the 47 G it
called the pair is one walk per body, and the second walk runs only for a body
whose trace the book lacks.

### D6 — The solver gets the residue, with the cheap tier always run.

The obvious and the shape-key answers stay where they are (D1 computes them
once). What they leave is the **residue**. Fourier-Motzkin and the fast paths
(ADR-270 D12) are run on every question of the residue, whether a book is
open or not; only the search of the engine is gated by the book and its
budget, as today. The 79,452 questions a book left unsearched in #4013 are
thus decided where the cheap tier decides them.

A cheap answer is decided again on adoption, never searched, and is no book
entry (supervisor, December 20, 2026, #4428). The cheap tier needs no book
and gives the same answer to the same question (D7), so every walk, the one
with the book alone and the searching one alike, runs it on each question the
book holds no entry for, before anything else: what it decides is no miss, is not searched (a `--locked` build still
searches nothing), and stays out of the walk's trace (ADR-270 D19 as
amended). Only what the cheap tier leaves is looked up in the trace or the
book, so a cheap answer that changes the walk's path does not make the walk
search again.

The cheap tier has a budget of its own, 64 branches (`lg_cheap_budget`)
against the search's 1024: it runs on every open question of every walk, and
a question of several remainders (a hash step) splits into thousands. On
`packages/logic` 64 proves the same sites in every file as 1024 did.

### D7 — The prover's run is a function of its request; its state is data.

A run takes a request (the package's fact programs, the published places of
other packages, a read-only book) and gives back the places, the sites'
answers and the book's new entries; the book is written once, at the end.
The function and point being proved (`proofs::in_function`, `with_book`)
are a value passed to whoever reads them, not per-thread state (#1123, option
D). Answers are shared by all threads in one store keyed by the question's
content, since an answer depends only on its question.

### D8 — A result may differ between runs where a budget cuts the work.

What each run proves holds (D3, D4); which of the provable sites it proves
may differ with the order the threads took, with the budget of the engine and
of a place's narrowing, and with the book. A run with a book may prove more
than one without. Nothing is promised about which run proves more; a site
that one run proves and the next leaves open is not a defect, and a check
that depends on the answer is checked at run time where it is not proved
(ADR-prover-checks-v2), so the program's meaning never changes.

### D9 — The driver moves into Nikaia first.

The per-file driver `panics.rs::infer` is moved into Nikaia before the graph
is built on it (no new Rust). The order of the builds: the driver into Nikaia;
the fact program (D1), first with its result ports, where 71 G of the walks
are; the graph (D2); the worklist on threads (D3, D4); the switch of the sites
and the lowering (D5, D6) with the rounds removed; then the census of #4014
again.

### D10 — The criterion.

On `packages/logic`, measured as in #4013 and #4014: the open sites that lack a
fact about a name made elsewhere (395 there) fall by most of their number, and
none proved before is lost except at a budget (D8); the instructions of a cold
`check --bounds` fall by more than the walks they remove (91 G and 52 G).

## 4. Considered and rejected

More rounds, or the rounds across files instead of per file: each round walks
every body again, which is where the time already is.

One query to the solver over the whole package, all functions' facts at once:
the solver is not where the time is, and a whole-package query grows with the
package where the residue does not.

An external Datalog engine or an analyzer in Rust: refused by the rule that
new features are written in Nikaia; the worklist and the places are a few
hundred lines.

Places that widen from nothing upwards (a least fixed point with widening):
a value mid-way does not hold, so the work could not stop early, and a reader
on another thread could not read a value that is not yet final. Narrowing
from the type's range keeps every value sound and needs no widening.

Requiring the same result in every run: it would forbid threads that read a
place while another narrows it, and an engine budget that reaches further when
it has time; the owner ranked both above it.

## 5. Consequences

The rounds of ADR-prover-found-facts-v1 (D11 *Widened*, #3386), and
`most_facts`, are removed when D5 is built; until then both paths stand. A
change to how a fact program is built raises the walk version (D19 there).
The census of #4014 (`tools/bounds-census.nika`) is the measure of D10 and is
run after each build of D9. The sites that know every name and stay open (405
in #4014) are not this ADR's; they are the cap, the goal asked whole (#4015)
and nonlinear terms.

## 6. What this does not decide

Whether the residue's cap of 48 facts (ADR-prover-walk-v1 D7) stays: with the
places' facts at each port a question may want more; to be measured after
D5, and changed in that ADR. Whether a goal is asked in parts (#4015): waits
for the census after D3. How many threads, and the budgets of D3 and D8: set
by measurement, not here. Whether the graph reaches across packages beyond
the published places.
