# ADR-prover-loops-v1: A Loop Is a Problem in Horn Clauses; the Compiler Finds Its Invariant With a Growing Portfolio of Strategies, Checks Every One, and Takes Proposals From Outside Programs, an LLM Among Them, Only to Check Them

**Status:** Accepted
**Date:** December 13, 2026
**Answers:** what the prover knows after a loop that changes a name a claim
reads, left open by [ADR-contracts-v1](adr-contracts-v1.md) §6 (*Loop invariants*) and D12;
whether an invariant must be written; how invariants are found; and how a
tool outside the compiler, an LLM among them, may help find them (issue
[#640](https://github.com/Nikaia-Foundation/Nikaia/issues/640))
**Related:**
[ADR-contracts-v1](adr-contracts-v1.md) D8, D11, D12 (what the prover reads; a claim carried back
through code; where the calculus stops); [ADR-270](adr-270.md) D1, D3-D7, D14,
D21, D22, D24, D25 (the three layers, self-contained queries, the committed
proof file, certificates, SMT-LIB at the edge, the strategy layer, `--locked`,
the logic as a public package, a counted budget); [ADR-258](adr-258.md) D2
(only who needs it pays); [ADR-359](adr-359.md) D2 (a second query only for a
claim left open); [ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D1 (an inductive bound, kept only
where it carries itself); [ADR-prover-stated-facts-v1](adr-prover-stated-facts-v1.md) §2 (what other tools do with
loops); issue [#599](https://github.com/Nikaia-Foundation/Nikaia/issues/599)
point 4; issue [#639](https://github.com/Nikaia-Foundation/Nikaia/issues/639)
(unrolling for special cases); Part III 13.2, 13.3, 14.2

## 1. Question

```nika
fn main(a: int) {
   assert(a > 0)
   assert(a <= 10)
   let mut i = 0
   let mut total = 0
   while i < a {
      i = i + 1
      total = total + 10
   }
   let b = 4 * example(a) + total
   assert(b > 40)
   assert(b < 181)
}
```

After the loop `i == a` and `total == 10 * a`, so `b` lies between 54 and 180.
The prover reads only names that do not change (ADR-contracts-v1 D8), and ADR-contracts-v1 D12
stops at a loop that changes a name a claim reads, so both claims are checks at
run time. Carrying a claim through a loop needs an invariant. Who supplies it -
the author, the compiler, or a tool beside it - and how, is the question.

## 2. How others do it

| Method | Tools | Strength | Weakness |
| :--- | :--- | :--- | :--- |
| A written invariant | Dafny, Wuffs, Frama-C WP, Why3 | exact, readable | the author writes and maintains it for every loop |
| Unrolling a short loop | SPARK (a `for` of at most 20 turns), CBMC, Kani | nothing to write | its cost grows with the turns; it stops at a limit |
| Closed forms of recurrences | LLVM's scalar evolution, Aligator | exact and cheap for counters and sums | only those |
| Abstract interpretation | Astrée, Frama-C EVA, IKOS, Clousot | always ends; a fact for every loop with nothing written | not directed at a claim; widening loses precision |
| k-induction | CBMC, ESBMC, Kind 2 | ordinary queries only | weak alone |
| Templates (Farkas) | Colón, Sankaranarayanan and Sipma | complete for the form chosen | the form is chosen in advance |
| Guess and check | Daikon, ICE learning, LLM-proposed invariants | strong; candidates from runs or a model | the guess is not deterministic |
| Property-directed reachability (PDR/IC3) on Horn clauses | z3's Spacer, Eldarica, Golem; SeaHorn, JayHorn, RustHorn translate programs to them | the strongest single method for integers, directed at the claim | large to build; it may search without end; its invariants are hard to read |

Horn clauses (CHC) are the problem these methods share: an unknown relation per
loop head, a clause for entry, one for a turn, one per claim. SMT-LIB writes
them in the logic `HORN`. This table is from memory, not checked against
sources.

## 3. Options

| Option | Example | Why it lost | See |
| :--- | :--- | :--- | :--- |
| Stop at the loop | both claims of §1 checked at run time | the compiler sees every line and proves nothing | D2 |
| Only written invariants | `assert(i <= a && total == 10 * i)` required in the loop | the author proves what the compiler can see; Nikaia does not make the author write what can be found | D3 |
| Only simple counters | `x = x + k` found, nothing else | the prover is meant to grow strong, not stop at the first easy case | D5 |
| One method, PDR from the start | Spacer's algorithm in the solver first | the largest piece first, while cheaper ones prove the common loops; it comes when the others are exhausted | D5 |
| Unrolling as the general way | `a <= 10`, so ten copies of the body | its cost follows the turns, not the claim; kept for special cases in #639 | D5 |
| The loop's form in the frontend | a Nikaia-only walk that knows `while` | another tool using the logic package (ADR-270 D24, #599) would get nothing | D1 |
| An LLM in the build | a model asked during `nikaia build` | a build would depend on a network, a service and chance; ADR-270 D4 and D22 keep a build to what the committed file holds | D6 |
| Trust a proposal | an invariant an LLM gave is used as given | a wrong one would prove a false claim | D4 |
| The compiler calls a service over HTTP | `nikaia prove` posts the problem to an LLM's address | the compiler would carry network code, keys and knowledge of providers that change faster than it does | D6 |
| A `let mut` known only until its first assignment | `x = x + 1; assert(x == 1)` checked at run time | every verifier follows assignments; the prover would stop at the first `+= 1` outside a loop | D9 |
| MCP as the exchange | the proposer is an MCP server | made for LLM tools; a learner from test runs or a foreign solver fits it badly, and an MCP server can stand behind a proposer program | D6 |

## 4. Decision

### D1 — A loop is a problem in Horn clauses, in the logic layer.

The logic layer (ADR-270 D1) states a loop without Nikaia's syntax: its state
names, what holds at entry, its condition, what one turn makes of the names,
each way out, and the goals at points in it or after it. This is the shape of
constrained Horn clauses over the logic's sorts. It is public as the rest of
the logic layer is (ADR-270 D24), and SMT-LIB's `HORN` is its import and export
at the edge (ADR-270 D6). The frontend translates a `while` or a `for` into it,
and the answer back into the program's words (ADR-270 D7). A `break`, a
`continue` or a `return` in the loop is a way out of its own, never folded into
the condition.

### D2 — A claim a loop stands before is asked through the loop, where it is left open.

A claim that reads a name a loop changes, after the loop or inside it, is first
asked without the loop. Where that leaves it neither proved nor refuted, it is asked
once more through the loop's problem (D1), as ADR-359 D2 asks once more with a
callee's summary. A claim decided without the loop never pays for it.

### D3 — Nobody has to write an invariant; an `assert` may be one, by the flow, not by its place.

The compiler finds the invariant itself (D5). An `assert` in a loop that reads
names the loop changes is a claim where it stands in the program's flow: it is
proved through the loop, and once proved it is a fact the search may use. What
makes it relate to the loop is which names it reads and how the flow reaches
it, carried back as ADR-contracts-v1 D11 carries any claim, not whether it stands at the
top of the body.

### D4 — Every invariant used is checked, whoever found it.

An invariant is used only once three ordinary queries (ADR-270 D3) are proved,
each with its certificate (ADR-270 D5): it holds at entry, a turn keeps it, and
it with each way out gives the goal. The invariant is kept in `nikaia.proofs`
with the strategy or the program that found it. Where it came from never
decides whether it is believed.

### D5 — Invariants are found by a portfolio that grows.

The strategy layer (ADR-270 D14) holds the methods and the order they are tried
in, each under the build's counted budget (ADR-270 D25), in this order:

1. closed forms: a name changed by the same constant on every path of a turn
   is its start plus that constant times the turns taken;
2. abstract interpretation over intervals and octagons;
3. k-induction;
4. guess and check, with candidates from the program's `assert`s and from test
   runs;
5. property-directed reachability (PDR/IC3), when the methods before it are
   exhausted and the solver is ready for it.

Item 4 also takes candidates from what a turn sets
([#5396](https://github.com/Nikaia-Foundation/Nikaia/issues/5396)): two whole-number names set from one value, a binary
search's `low = middle` and `high = middle`, offer `low <= high`, and of each
what held of the other where the loop is reached (`low <= xs.len()` from
`high == xs.len()`).

A claim none of them proves stays a check at run time; nothing is proved that
the certificate does not show.

### D6 — Outside programs, an LLM among them, may propose invariants; a proposal is only checked.

A **proposer** is a program named in the manifest's `[prove]` table. It is run
only by `nikaia prove --propose`, never by `nikaia build`, `run` or `test`. It
is handed, in a versioned format on its standard input, each loop problem the
build left open, in SMT-LIB `HORN`, with the source of the loop and the names
it reads; it answers with candidate invariants as terms over those names. Each
candidate goes through D4; what passes is written to `nikaia.proofs`, which the
next build reads and `--locked` checks without searching (ADR-270 D22). A wrong
proposal costs time and nothing else. Sending the program's code to a service
outside the machine happens only by that command and that entry, never by
itself. The same interface takes an LLM, a tool that learns from test runs, or
another solver that does what D5's strategies do not.

**The exchange is a child process and one JSON line per problem, each way**, as
`protoc` plugins and language servers talk to their host. The compiler starts
each proposer once, writes one line per open problem to its standard input -
`{"version": 1, "id": …, "problem": …, "source": …, "names": […]}`, the problem
in SMT-LIB `HORN` - and closes the input after the last; the proposer writes
one line per problem it answers to its standard output -
`{"id": …, "candidates": [ … ]}`, each candidate an SMT-LIB term over the
names - and ends. What it writes to standard error is shown to the user. A
proposer that fails, ends early or writes a line that is not this is one helper
lost: the others and the built-in strategies go on, and nothing is proved by
it. What a provider, a model, a key or a prompt is lives in the proposer, not in
the compiler. `--propose=CMD` names a proposer for one run without the
manifest.

### D7 — The report says what carried a proof through a loop.

`--asserts` names, for a claim proved through a loop, the invariant it used and
where that came from; for one left open, the loop and the names it changes.

### D8 — The criterion.

What a loop's proof costs is held to the build it serves: lowering the
standalone files and `std`'s tools with the search through loops costs at most
5 % more instructions than without it, every invariant used passes D4, and
§1's two claims are proved.

### D9 — A `let mut` binding is followed through each assignment.

A `let mut` whole-number binding that no call is handed and no lambda or
deferred body changes is a name of the prover from its `let` on, with its
value. An assignment gives it a new value the prover reads as a new name
(`x = x + 1`: the new `x` is the old one plus 1, the static single assignment
form of Dafny, SPARK, CBMC and Kani); after a branch that changes it on one side
or both, it is one side's value or the other's, as the branch it took says;
what a loop changes is read through the loop's invariant (D2). Before its first
assignment it is a binding that does not change, as ADR-contracts-v1 D8 reads one. A
binding handed to a call or changed from a lambda stays outside: another piece
of code could change it while the prover believes a value. A claim decided
without these names never pays for them (D2, ADR-258 D2).

**A change inside a statement counts from where it runs** (#5417). Where a
block or a call in an expression changes a followed name, its value is unknown
to everything that runs after it: the parts to its right (operands run left to
right, Part I), the branches, arms and turns the expression decides, and the
statements after. A condition says of such a name only what an operand of its
`&&` (of its `||`, where it fails) reads after the last change:
`self.step() && self.at < n` says `self.at < n`, and `self.at < n &&
self.step()` says nothing of `self.at`. A `while`'s condition that reads what a
turn changes is asked at the head of any turn, not only of the first. The walk
of ADR-prover-walk-v1 reads a condition the same way.

### D10 — The checks the compiler writes itself are asked through a loop too.

```nika
assert(xs.len() == 16384)
while true {
    if xs[at] == 0 { return at }
    at = (at + 1) & 16383
}
```

An index's check, an overflow check and a shift's check are claims as an
`assert` is. Each one that reads a name a loop changes, and that the walk of
ADR-prover-walk-v1 leaves open, is asked once more through the loop's problem
(D2), and is proved or stays as D4 says, in every build (D14). It changes what
is proved and therefore what is written, never what a program means: a check
that is not proved stays, and the program stops where it would stop with
every proved check kept (`checks` at `keep`, ADR-prover-checks-v2 D14).

**Why.** The fastest loops over a buffer carry their bounds from one turn to
the next - a position that only grows below a length, a slot masked into a
table - and a program should not have to restate them as an `assert` to lose
the check, as D3 says for every invariant. Rejected: an `assert` per loop in
the program, against D3; a separate setting per kind of check, which nobody
would set apart.

### D11 — In every build, a field of every element of a list is one summary.

A loop that writes `xs[at].f` for a whole-number field `f` keeps one fact for
`f` over all of `xs`'s elements (array smashing, as Astrée and Frama-C/EVA do):
a write to one element is a weak update, so the summary afterwards holds the
old value or the new. The summary is related to the loop's counters by two
templates, `f <= c + n` (an octagon) and `|f| <= K * g` for a field `g` written
in the same turn, where each turn adds at most `K` to `f` and at most 1 to `g`.
That is what a table of counts and sums per key needs: `count` is at most the
rows seen, which the input's length bounds, and `|sum|` at most the largest
value times `count`. Where per-worker tables are merged, the counts add up to
at most the whole input's rows, as ADR-367 says of a fold's accumulator.

The summary is carried across calls too: where the list is a field of a fold's
accumulator (`Table.slots` in a `Par::fold`), each element's field is bounded
over the whole fold as ADR-367 bounds a counter of the accumulator: every call
of the step and of the merge is one turn, so `count` is at most the rows the
fold has read and `|sum|` at most `K` times that, wherever the step is split
into methods. A fact a method cannot see at its entry is not needed then.

Rejected: quantified invariants and ghost variables written by the program
(Dafny, SPARK), which ask the program to write what the walk can find (D3); array partitioning (Cousot,
Cousot and Logozzo), whose cost buys precision per slot that no check here
needs; full polyhedra, where the two templates suffice. Like D10 it changes
what is proved, never what a program means ([#770](https://github.com/Nikaia-Foundation/Nikaia/issues/770)).

### D12 — A loop with a constant trip count of at most 16 turns gets per-turn interval candidates.

([#639](https://github.com/Nikaia-Foundation/Nikaia/issues/639).) Where a loop's number of turns is a constant the
prover reads (a range over literal bounds, a counter against a literal limit)
and at most 16, the portfolio (D5) proposes, for each whole-number name the
loop changes, an interval indexed by the turn: at the start of turn `k` the
name lies in the interval that `k` turns of the body give from its start. Each
candidate is checked like any other (D4); one that does not hold is dropped,
and the claim falls back to the other strategies. A `throw` inside such a loop
is an exit of the loop, not a turn. This is unrolling for a special case, not
the general way (ADR-prover-stated-facts-v1 §2: SPARK unrolls up to 20 turns): beyond 16 turns, or
with a trip count the prover does not read, nothing is proposed, and only a
claim that needs the candidate pays for it (ADR-258 D2). It lets a range built
up digit by digit over a few turns (`v = v * 16 + d`, four turns) be proved,
which interval widening loses. Part III 14.2 says it with the build.

### D13 — A `for` loop counts its turns; a name that grows by at most `k` a turn is bounded by `k` times the turns.

(D5 item 2 names octagons, ADR-prover-walk-v1 D11 bounds every length below
2^60; this joins them. It changes what is proved, never what a program means.) A `for` over a list, a
map, a set or another collection with a length has a turn count `t` the
program cannot name: at the start of each turn `0 <= t < len`, where `len` is
the collection's length where the loop is reached (a `for` cannot change what
it walks), and `t` grows by one at each end of a turn, a `continue` included.
A `for` over `a..<b` has `t < b - a` and its binding equal to `a + t`. A
`while` has no turn count of its own; a name the loop grows by exactly 1 on
every path of a turn stands in for it (`i - i@`). For each whole-number name
`n` the loop changes only by adding constants of one sign, at most `k` in
size along any path of one turn, the portfolio proposes `n - n@ <= k * t`
(or `n@ - n <= k * t`), and `n - n@ == k * t` where every path adds exactly
`k`. Each candidate is checked like any other (D4). So `at += 1` in
`for x in xs`, from `at = 0`, is proved: `at < xs.len() < 2^60`. The walk of
the checks (ADR-prover-walk-v1) takes these candidates, as it takes #711's
growing counters, and they are also the portfolio's for D10. A name grown by an inner loop, by a
non-constant amount, or reset in the loop gets none of them. Part III 14.2
says it with the build.

Two such names that only grow are related the same way, whether or not
anything counts the turns (#1634: a counter is proved from the bound of the
loop that raises it, never assumed): where no path of a turn
adds more to `n` than to `m`, `n - n@ <= m - m@` holds at each head, D5 item
2's octagon. So in `while a < cap { if c { a += 1; b += 1 } }` the `b += 1`
lies below `cap`. A counter no such bound reaches stays checked, and the
`--bounds` report names the loop that raises it (D7).

A `bool` name is a number to the walk, `1` where it is `true` and `0` where it
is `false` (#1634, #1787). What held where a loop sets a flag `true` is
offered as the guess `!flag || fact`, D5 item 4, and checked like any guess.
An `if` whose branches leave a name up in one and down in the other keeps each
fact of one branch the same way, `!flag || fact` or `flag || fact`. So the
search in `fix_diff`, which sets `found` only under `b <= now.len()` and
otherwise sets `a` and `b` to the lengths, proves `was[k]` for `k in i..<a`.
Under `found` the walk knows no more than what held where `found` went up:
`a <= was.len()` gives no read `was[a]`.

A whole-number name a turn sets to `e % m`, or by `n %= m`, with `m` a
constant of at least one, is offered the guesses `0 <= n` and `n <= m - 1`
(#1690), D5 item 4, each checked like any guess. So the generator
`state = (state * 1103515245 + 12345) % 2^31` keeps `state < 2^31` at each
head, and its product is proved; where `e` can be negative, `0 <= n` is
dropped and `n` stays unbounded below.

A name each turn scales takes its bound from the number of turns (#1644).
Where every path of a turn gives a whole-number name `v` at most `a * v + b`
(constants `a >= 1` and `b >= 0`), and `v` starts at or above `0`, then `v`
keeps its least start at every head and past the loop. Where the loop also
turns at most `k` times, `v` lies at or below `f^k(hi)`, where `f(x) = a * x + b`
and `hi` is the greatest start. The walk computes that bound as a
constant while it stays below `2^62`, so no product of two unknowns reaches
the solver. `k` comes from a range's span or from a condition `x < e` over a
counter that grows. When the loop multiplies, `e` must be a constant. So
`while tries < 40 { cap = cap * 2; tries += 1 }` from `cap = 16` proves
`cap * 2`, and `tries < n` leaves it checked.

A name that only grows keeps its start: where every path of a turn changes a whole-number
name `n` only by adding amounts the walk proves at least `0` (at most `0`),
constant or not, the guess `n >= n@` (`n <= n@`) is offered, D5 item 4, and
checked like any guess. So `while i < n { let len = (chars[i] as i64) + 1;
... i += len }` from `i = 0` keeps `0 <= i`, and `chars[i]` is proved. It
bounds one side only; the turns still bound nothing for such a name. A
decoder whose segments advance by a length read from the data, Base85N's
among them, needs it.

### D14 — Every build asks its checks through a loop; the search runs once.

Every build asks an index's, an overflow's and a shift's check that a loop
leaves open through the loop (D10), and D11's summary holds in every build.
`unproved-checks` ([ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D5) reads that same proof, so `error`
refuses what `--bounds` lists as checked and nothing the build proves (#5396).
It changes what is proved, never what a program means, and there is no
setting for it: the word `prove-through-loops` in `optimization` is refused
with a message that names this decision, and a test program has one
`--bounds` expectation, `NAME.bounds`.

**Why every build.** The search for an invariant runs once (ADR-270 D4): its
result is an entry of the committed `nikaia.proofs`, and a later build only
reads it and checks it with the three queries of D4; `--locked` searches
nothing. The number that decided it, from callgrind on the quicksort of
`tests/mut_list_length_kept_across_call.nika` as a project: the first build
with the search counts 355 M instructions, a rebuild after a source change
313-317 M with the proof file and 313-314 M without the search, so with the
entries present it costs nothing measurable; only the first search pays (on
single files without a proof file, +0.6 % for `cexport_model.nika`, +18 % for
`project_features.nika`). A body without a proof file (a single `check FILE`,
the lowering of `std`) pays the search each time it is checked, as an
`assert` asked through a loop does.

**Rejected:** a setting that asks through a loop only in some builds (for
one, only where `checks` is at `remove`): it keeps two settings of what is
proved, a cache key and two expectations per test for a cost the proof file
removes.

### D15 — A list that grows in a loop is a flag; what held where it grew is kept, the names the loop changes projected out.

([#1848](https://github.com/Nikaia-Foundation/Nikaia/issues/1848). It changes
what is proved, never what a program means.) D13's flag paragraph offers what
held where a loop sets a `bool` `true` as the guess `!flag || fact`. That rule
names no walk, so it holds for the walk of `assert`s and preconditions as for
the walk of the checks. A list that grows inside a loop, by `push` or any
growth the walk models for its length, is such a flag: what held where it grew,
F, is offered past the loop as `v.len() == v.len()@ || F`. A fact in F that
reads a name the loop changes after the rise is not dropped. That name is
eliminated using the bounds D13 proves for it at the loop head (its start and
its direction). Elimination works on at most 2 names and at most 8 facts;
beyond that the fact is dropped, which only weakens the guess. Each guess is
checked as D4 says, asked only for a claim left open (D2) and cached (D14).
Criterion: lowering the standalone files and `std`'s tools costs at most 5 %
more instructions. Facts about a list's elements stay under *Not decided here*.

### D16 — The ledger's panics inference asks through a loop too; the lowering takes its proofs.

([#2451](https://github.com/Nikaia-Foundation/Nikaia/issues/2451). It changes
what is proved, never what a program means.) Asking through a loop is what
every build does (D14), not a setting, so what a ledger says may depend on it.
The ledger asks each unit's checks through a loop as D14 says. The lowering
reuses the ledger's proof of a unit and asks again only a check that a
published `ensures` or `requires` of another unit could close. A ledger may
then list fewer `panics`, which only strengthens it.

**Why.** Otherwise the lowering proves every unit a second time, through
loops, beside the ledger's proof without them: in `nikaia check` of
`packages/logic`, that second proof is 100.5 G of 303.4 G instructions.
Criterion: no second proof in the callgrind of `nikaia check` on
`packages/logic`, and the first search of the standalone files costs at most
5 % more instructions. Rejected: a ledger without loops beside a cached
lowering proof, which keeps two answers to one question.

### D17 — A file lowered with its tests is proved once, with its tests.

> **Replaced by D18 (2026-12-14, #3756):** the tests stay in the one proof, but
> as `test` blocks the walks read conservatively, not as functions. The text
> below keeps the decision as it stood.

([#3303](https://github.com/Nikaia-Foundation/Nikaia/issues/3303). It changes
what is proved, never what a program means.) D16 has the lowering take the
ledger's proof of a unit. A file with `test` blocks is lowered with its tests
as free functions, so the lowering's unit is not the ledger's: a ledger that
proved the file without them leaves the emit no kept proof for the parse it
lowers, and it proves the whole file again (`emit sv_simplex.nika` 45.9 s,
0.085 s with its 13 `test` blocks removed). So the ledger proves such a file as
the lowering lowers it, its tests included, and keeps that proof under the key the
lowering asks with; the emit reuses it as D16 says. The tests stay in the one
proof because they can change it: a test can write a field (ADR-contracts-v1) and call
a private function, whose derived preconditions are what all its callers prove
(ADR-prover-found-facts-v1 D11). A ledger entry of a private function may then
carry fewer facts, which is what the lowered code needs. Criterion: the second
proof is gone from the callgrind of `nikaia lower-std` on `packages/logic`, and
the emit of `sv_simplex.nika` needs at most a third of the instructions of a
second proof.
Rejected: taking the no-tests proof for the file's functions, which D11 and
ADR-contracts-v1 make unsound once a test calls or writes; proving the test functions as
a unit of their own beside the file, which leaves the same question for the
callees they reach.

### D18 — A file is proved once, with its `test` blocks left in; its lowering with the tests as functions takes that proof.

([#3756](https://github.com/Nikaia-Foundation/Nikaia/issues/3756). It changes
what is proved, never what a program means.) D17 proved a file with tests as
the lowering lowers it, each test a free function. That proof is not the one
`nikaia build` makes, so the walks found nothing of it in the package's
`nikaia.proofs` and searched the file a second time: logic's `ledger panics`
in `lower-std` went from 43 s to 94 s with one test in `sv_simplex.nika`.

So a file is proved with its `test` blocks left in, not compiled, by every
command. `nikaia build` and `nikaia check` still neither check nor emit a test
(ADR-testing-v1 D1): they set it aside (`Program.set_aside`), where only the walks
read it. The walks read a test as code that may change what the file's
functions rely on, and give up each fact it could break:

* a list field's bound, where a test writes or hands on the field (ADR-contracts-v1
  D19, `fields_item`);
* a rule found between private list fields, where a test of the file writes,
  grows, empties or reorders one of them, or hands it on, as a file beside
  does (ADR-contracts-v1 D21, `bounds_tests_changed`);
* a derived precondition of a function a test names (ADR-prover-found-facts-v1
  D11, `derived_item_names`).

The lowering of the same source parsed again with its tests as functions takes
that proof (`bounds::hand_over`): both parses read the same bytes, so their
nodes have the same ids and their bodies stand at the same places. Each
`test` block's body is walked last, as a function no one calls, for what its
own lines prove (a list's `len()` is not negative, an index its own loop
bounds); it changes no rule and derives no precondition, and the test
function the lowering makes of it keeps exactly those facts.

`nikaia test` proves a package's files the same way (2026-12-16): the test
build parses each file with tests again for them and keeps the parse with its
`test` blocks beside it (`modules::Unit.proved`); the ledger checks the files
with the tests as functions, and the walks prove the kept parses and hand the
proof to them (`panics::infer`, `walked_as`). The test build's walks are then
the build's, and its questions the ones `nikaia.proofs` answers: walked with
the tests as functions, `sv_simplex.nika` searched every question of its walk
over its returns a second time, and a cold `nikaia test` in `packages/logic`
took 185 s rather than 85 s.
Criterion: no second walk of a file with tests in the callgrind of `nikaia
lower-std` on `packages/logic`, and the lowered library proves at least what
D17 proved, but for the facts a test breaks.
Rejected: proving each test against the proof without tests and asking again
only where it conflicts, which needs a record of every fact a walk read; a
check at the test's call, which can refuse a correct test or hide a defect in
the library (decision paper `docs/decision-3756-tests-and-proofs.md`).

### D19 — A file's walk is kept across compilers of the same walk version `x`; `y` only proves more.

(Owner, 2026-12-15. It changes when a file is walked, never what a program
means.) The first `nikaia test` after a new compiler walked every file again,
since the build cache is keyed by the compiler: 186 s in `packages/logic`, 34
of 35 stack samples in the walk, though the package's `nikaia.proofs` answered
every question. The checker checks each answer's certificate, but not that the
walk asked the right question, so a walk is trusted by its version instead.

The walk has a version `x.y` (`bounds_proven.nika`, `WALK_VERSION`):

* `x` is raised by a change after which a walk kept from before may hold what
  is not so: a soundness fix, a fact that means something else, a walk that
  proves less. Every kept walk is then walked again.
* `y` is raised by a change that only proves more. A walk kept from before
  still holds; walking again is optional and finds more.

A change to the walk's files (`bounds_*`, `prove*`, `prover_*`, `fold_bound`,
`emit_locals`, `bounds.rs`) raises one of them: `scripts/pre-push.nika` is red
(`walk-version`) where such a file is staged and `WALK_VERSION` is not. In
doubt, `x`.

What a file's walk found (`bounds::Proven`), and what its walks over fields
and returns found before any file of the package is proved (`bounds::found`,
#3840), are kept in the user cache (`walks/`) under a key of `x`, the
package's sources, the file, whether a book is open (with none, every
question is searched and a walk can prove more), the checker's facts and the
contracts the walk reads, and what the package's other files handed it; not
the compiler. With each is what it asked of `nikaia.proofs`
(`proofs::recorded`). A build that writes the book takes it only where the
book still holds every answer as the walk read it (a digest of the entries:
one edited since may not check, and is searched again, ADR-270 D20, #4665)
and none of the questions it left open
(`proofs::keep_recorded`, as `lower-std`'s cache, #2931), so the book it
writes is the same; a run that writes no book takes it as kept, its answers
checked when it was walked (`nikaia test` walks with the test functions'
checker facts and asks what the build's book lacks). Else the file is walked. A walk is always written; it is read except in `lower-std`,
with `--locked` or `--search-unproved`, where `CI` or `NIKAIA_FRESH_WALKS` is
set, and where the walks are counted (`NIKAIA_WORK_LOG`, `NIKAIA_PROVER_COUNTS`):
those walk afresh, so a raised `y` reaches the committed books and CI.

*Amended 2026-12-22 (integration speed; the cause is measured in the commit):*
**a run shares the walks it made itself.** `scripts/ledgers.nika -- --check`
builds each package `--locked` in a new cache, and every package that depends
on `packages/logic` walked it afresh. A caller that made the cache for its own
run says so with `NIKAIA_RUN_WALKS`; then a kept walk is read under `--locked`,
where `CI` is set and where the walks are counted by `NIKAIA_WORK_LOG` too.
Nothing older can be read there, so a raised `y` still reaches the committed
books and CI. Every such read, a dependency's included, is held to the strict
rule: this walker's own `x.y` asked the record, and the open book holds every
answer and trace in it and none of the questions it left open. The walk is a
function of the key and those answers, which this run checked where it walked,
so a fresh one would find the same. A kept walk holds its `WORK` line and logs
it again, so the work gate's sums are those of walking each time. A `--locked` build whose book lacked an answer
or a trace leaves a record nothing takes, with or without the variable: the
record did not say what was lacking, and a build after it would have passed.
Nothing else changes where the variable is not set.

*Amended 2026-12-23 (integration speed, #4715):* **`lower-std` takes the walks
an earlier pass of its own walker kept.** A regeneration runs `lower-std`,
builds, and runs it again until nothing moves, and each pass walked every file
though the walker was the same. A `lower-std` that writes now keeps each walk
under a second key and reads only that one. The key holds, beside the plain
key, what a version cannot say:

* **the walker's digest** (`walker_digest.nika`): the hand-written Rust below
  `crates/` and its ledgers, whole; `rustc` and `Cargo.lock`; and of the
  compiler's lowered Nikaia each declaration a walk reaches by name from
  `proven_run` and `found_walked` in `bounds.rs`, an `impl` with its type, a
  name declared twice for both. The reach is worked out in each run, never
  listed: through the Rust by each file's modules and `use` lines, and in doubt
  by every declaration of a name; what no name leads to always counts (the
  parser's `grammar!`, an `impl` for a type of `std`). The lowered text counts
  and not the `.nika`, since a changed emitter changes the walker and not its
  source; the name of the lowered set does not count.
* **what the walk reads beyond the plain key**: the package's trees with their
  nodes' numbers, and every fact of the checker. `lower-std` numbers the nodes
  it builds itself by their file (`walker_ids`), so that they are the same
  in each run.

The digest is read from the disk and holds only where the disk is what the
compiler was built from: `build.rs` bakes in the hash of the same files, and
the index names the lowered set compiled in. Where either differs, no digest is
said and every file is walked. A walk that numbered new nodes is not kept so.
Every walk taken is held to the strict rule above, so the book written is that
of walking again. `--locked`, `CI`, `--kani`, `--search-unproved`,
`NIKAIA_FRESH_WALKS` and the counted runs walk afresh as before, and so do
`lower-std --bounds`, `--asserts` and `--findings`. `WALK_VERSION` stays what
every other build goes by.

*Amended 2026-12-29 (integration speed, #2154):* **the Rust of `nikaia/src`
counts by what a walk reaches, as the lowered compiler does.** Counted whole, a
comment in `main.rs` made `lower-std` walk every file again, 180 s, and so did
a merge that moved any file there. Now the digest holds the text of each
declaration reached from the walking functions and from the rest of
`bounds_run.nika`, which keeps a walk and reads it back, with the `use` lines
of each file that holds one and the lines that say which file a module is.
What a run hands a walk from elsewhere is in the key or in the recorded reads,
by content. In 29 merges of `develop` replayed, the reach did not differ once
between the merge as git made it and as it was lowered. The ledgers, the crates
below `crates/unsafe`, `build.rs` and `nikaia-std` still count whole, but for
the line of an index that names its lowered set: each lowered file counts
itself.

The compiler is named by its `rustc` and by the packages `Cargo.lock` takes from
elsewhere, not by the compiler's own identity, which hashes every source and
moved with that comment too. **A walk is keyed by the names the file's table
held when the run first asked**, not by those it holds when the walk's turn
comes: a walk that reads a text's hole adds the hole's names, so a pass that
was taken left fewer than one that was proved, and every walk behind it was
lost. A hole's names stand in the file's text, which the key's words are read
from as well.

Criterion: a second `lower-std` after a change the walker does not reach takes
every walk it kept, and the files it writes are byte for byte those of a run
with nothing kept; after a change of a function the walker calls it takes none.

Criterion: `nikaia test --filter` in `packages/logic` after a compiler build
that leaves `x` takes the kept walks, the frontend in seconds, not minutes.
Rejected: keeping a walk for any compiler, which keeps a fact a soundness fix
withdrew; keying it by the walk's source files, which a comment or a rename
changes as often as a fix.

## 5. Reasons

* **The compiler sees the loop; the author should not have to restate it.**
  The prover finds; it does not demand.
* **One problem, many methods.** Horn clauses are what every method in §2
  solves; fixing the problem and not the method lets the portfolio grow, and
  lets #599's users and outside solvers speak the same form.
* **Only what is checked counts.** D4 makes the source of an invariant
  irrelevant to soundness, which is what allows an LLM, a heuristic or a
  foreign solver to help at all.
* **A build stays a function of its inputs.** Proposals and free search add to
  `nikaia.proofs`; a build reads it (ADR-270 D4).
* **Cheap first, strongest when ready.** The common loops are counters and
  sums; the methods that prove them end always and cost little.

## 6. Consequences

* **Part III 14.2** reads a `let mut` through its assignments (D9) and a name a loop changes through the loop's invariant
  and says what `--asserts` shows; **13.2** has `nikaia prove --propose`;
  **13.3** the `[prove]` table.
* **What it costs.** The loop's form and its translation; one more query round
  for a claim left open; each strategy as it is added; a proposer's format.
* **What it risks.** A wrong translation of a loop into clauses would ask the
  wrong question - the certificate checks the arithmetic, not the translation,
  as for ADR-359's summaries. The public loop form is a promise to the logic
  package's users and is chosen with that weight.

**Not decided here:** invariants over a list's elements and other quantified
facts; loops in a function's result summary (ADR-359); unrolling beyond D12's
constant trip count of at most 16 turns; which proposers the project ships, if any.
