# ADR-prover-walk-v1: The Compiler Walks Each Body Forward and Keeps the Linear Facts That Hold — Names, Paths, Lengths and the Goals It Asks

**Status:** Accepted
**Date:** November 29, 2026 (the consolidation, #1790; the decisions themselves October 3 to November 15, 2026)
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decision was reached
**Answers:** which facts the compiler knows where it asks whether an index,
an operation or a shift can fail, how it gathers them, and how it asks the
solver
**Supersedes / Related:** takes the decisions on the walk from the numbered
records now in the history, with new numbers;
[ADR-prover-checks-v2](adr-prover-checks-v2.md) (what is done with a proof),
[ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) (what the compiler
finds about data and across calls),
[ADR-prover-refusals-v1](adr-prover-refusals-v1.md) (what a build refuses) ·
[ADR-contracts-v1](adr-contracts-v1.md) D4 (a precondition is an `assert` at the top), D9-D10 (what the prover reads),
[ADR-270](adr-270.md) D1 (Fourier-Motzkin in the logic layer), D5 (a check is dropped only on a certificate its checker accepts), D19-D23 (`nikaia.proofs`),
[ADR-collections-v4](adr-collections-v4.md) D13 (an assignment's value is computed before the place it writes),
[ADR-prover-stated-facts-v1](adr-prover-stated-facts-v1.md) (`ensures`), [ADR-375](adr-375.md) D5
(`ensures_each`; "other searches take the same entry when a program needs
it"), [ADR-prover-loops-v1](adr-prover-loops-v1.md) D13 (a `for` counts its turns),
Part I 2.2 (a length is an `i64`), Part III 14.2 and the
`optimization` paragraph of `30-nikaia-tooling.md` (what a proof reads)

## 1. Question

An index, an operation on whole numbers and a shift each have a goal: `0 <= i
< xs.len()`, a result inside its type, a count below the width. The solver
answers a goal only from the facts it is given. **Which facts does the walk
keep, where does it learn and forget them, and which does it hand the solver
for each goal?**

Two of the gaps it had (#1053): `while i < xs.len() { i += 1 }` is proved
where `xs`'s elements take space and left checked where they do not
(`Vec[Z]` with `struct Z {}`), although `i < xs.len()` alone keeps `i + 1`
inside `i64`. And `let parts: Vec[ref String] = path.split(".").collect()`
followed by `parts[0]` is left checked, although `split` never yields
nothing. About 160 indexes of constant position and many counters in
`tools/*.nika` stopped at these two (D13, D14).

How others do it, and the options weighed, are
[ADR-prover-checks-v2](adr-prover-checks-v2.md) §2 and §3: the walk is the
range-check elimination of HotSpot C1 and RyuJIT, widened to the facts a
program's own guards give.

## 2. Decision

### D1 — `aggressive`: the solver, from the facts a forward walk keeps.

Each function body is walked forward, keeping the linear facts that hold at
each point, over whole numbers and the lengths of `std`'s lists, text and
maps:

* a `let` and an assignment (`n = e`; `n += d` and `n = n + d` rewrite every
  fact about `n` to the new value), a range's bounds for its binding, a
  parameter's unsigned type, a counter that starts at a literal and only
  grows (never negative);
* the condition of an `if` in its branches, its denial after a branch that
  leaves; a `while`'s condition in its body and its denial after it, where
  the body has no `break`; the left side of `&&` and `||` where the right
  side runs;
* a list's length from what built it: a literal's count, `resize(n, …)`,
  `push`, `insert`, `remove`, `clear`. A method not known to keep the length
  forgets it; a name handed to a call that may change it - a `mut`
  parameter, or a callee this program does not declare - forgets it.

**Polarity decides what a condition says.** A condition is read as a formula
it implies: of `a && b`, what is known of either half; of `a || b`, something
only where both halves are known. Its denial is read the other way round:
`a || b` false says what is known of either half false, and `a && b` false
says something only where both halves can be denied. Reading `a && b` as `a`
under a negation would prove what does not hold.

A conversion keeps its value or stops the program (Part III A.2), and so does
arithmetic: a fact about `x as i64`, or about `2 * v + 1`, is a fact about the
number, wherever the program goes on.

**The walk follows the order the lowering runs things in.** An assignment's
value is walked before the index it writes at, because the value is computed
first (ADR-collections-v4 D13): in `xs[2] = xs.pop() ?? 0` the list is shorter by the
time the write happens. A call's receiver comes before its arguments, and its
effect after both.

**A `match` arm starts with nothing known.** Its pattern may bind a name that
hides an outer one.
A guard (`k if k < 10 =>`) gives its arm nothing, and the arms below a
guarded arm learn nothing from it: a claim that needs the guard stays a check
at run time, as `if`/`else if` would prove it (supervisor, cleanup lane,
2026-12-13, #1022; read when a program needs the guard's fact).

At a loop's head, every fact about a name the body changes is forgotten, and
what holds of it everywhere - never negative - is said again. A name a
lambda, a task, an `overlap` branch or a `select` arm changes has no facts at
all. A question is asked with at most 48 facts, so a long body costs the solver
what a short one does; which 48 is D7.

The goal `0 <= i && i < xs.len()` is asked of Fourier-Motzkin (ADR-270 D1); a
check is dropped only where the answer is *proved* and its certificate passes
the checker (ADR-270 D5). `x.len()` is a number of the proof only where the
checker typed `x` as a `std` list, text, map or set: a `len()` a program
writes for its own type may say anything.

### D2 — The walk's answers are recorded in `nikaia.proofs`.

Every answer a build uses is recorded there with its evidence (ADR-270
D19-D23), the walk's as much as a claim's: a build is a function of the
sources and the committed file, whatever the solver's search does.

### D3 — A field is a name of the walk while nothing can change it.

A path of fields from a name, `t.slots`, `p.end`, `self.at`, is read as a name
of its own: a number at the path is one, and `t.slots.len()` is a length (D11)
as a list binding's is. A fact about a path holds from where it is learned
until something may change the path:

* **through a parameter the function only borrows** (Part I 6.5), never in the
  body - the value is lent for the whole call, and a lent value does not change
  while it is lent;
* **through anything else** - a `let`, a `let mut`, a parameter the body keeps,
  `self` in a method that changes it - until the next write to the path or to a
  path it is part of, a call handed the path's root or a part of it to change, a
  method on it that changes its receiver, or a lambda, a task, an `overlap`
  branch or a `select` arm that sees the root. Where the walk cannot tell, the
  fact is dropped, as [ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D1 drops a list's bound.

A precondition (ADR-contracts-v1 D4) may read a path from a parameter, and a caller
proves it as it proves any other.

Scanners keep a cursor and a buffer in one value (`self.at + 1 <
self.c.len()`), tables keep their slots in a field, and work is cut into
pieces that carry their bounds: the field is where such a program keeps the
numbers a check is about, and a walk that forgets them at the dot proves none
of it. Copying each field into a `let` first is the same proof with a line per
field, asked of every program.

### D4 — A path through one element is a name of the walk too.

*October 22, 2026, #781.*

`t.slots[at].sum`, a path of fields through one element of a list that is
itself a path (D3), indexed by a name, is a name of the walk as `t.used` is:
`unsafe { assume(t.slots[at].sum <= B) }` bounds it, and `t.slots[at].sum += v`
is proved from that. What is known of it holds until

* `at` may change;
* a write may reach the same fields of any element of `t.slots`: a write
  through `t.slots[j]` to the same field, to a part of it or to a whole it is
  part of, `j` any index, the same name or another, since the walk does not
  tell indexes apart; a write to the whole element; a method that may change
  an element;
* anything D3 lists for `t.slots` itself.

A write to another field of the same element keeps it: `t.slots[at].min = v`
cannot change `t.slots[at].sum`. An index that is not a name makes no path;
a write through it drops what is known of every element.

An aggregation loop keeps its sums in the elements of a table, and the bound
that keeps them from overflowing is about the element the row lands in: a
walk that knows fields only from a name proves none of the four writes a row
makes.

### D5 — An element is a name of the walk as a field through one is (supervisor, 2026-11-14, #1596).

`xs[c]`, one element of a list that is a name or a path (D3), indexed by a
name or an integer literal, is a name of the walk as `t.slots[at].sum` is
(D4): a number at it is one, `xs[c] += k` asks its overflow goal ([ADR-prover-checks-v2](adr-prover-checks-v2.md) D2, [ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D1),
and `xs[c] / d` reads it as a term. A list literal bound by a `let` or a
`let mut` gives what it holds at each literal index (`let mut xs = [2147483647,
0]` gives `xs[0] == 2147483647`). What is known of `xs[c]` holds until what
D4 lists for `t.slots[at].sum` with `xs` for `t.slots` and `c` for `at`: `c`
may change, a write to any element of `xs` (the walk does not tell indexes
apart, literal or not), a method that may change an element or the length, and
anything D3 lists for `xs` itself. An index that is neither a name nor a
literal makes no name, and a write through it drops what is known of every
element.

D4 already follows `t.slots[at].sum`; an element with no field after it is the
same path one step shorter, and leaving it out let `xs[0] += k` overflow at run
time where `x += k` beside it is refused (#1586, #1594).

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): D4's rule without the field, no
written form.

### D6 — A shift's count is a goal of the walk, as an index is.

```nika
if dot > 28 { throw BadRow {} }
let digits = (w & keep) << (28 - dot)      // 0 <= 28 - dot < 64: no check
```

A shift whose count is not a literal, `x << k` and `x >> k`, asks
`0 <= k < w`, `w` the width of `x`'s type, as an index asks `0 <= i < len`.
Where the walk proves it, `proven-overflow-checks:remove` writes the shift without
its check; where it does not, the shift is checked as Part I says, and a
count it shows outside is an error as [ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D1 says.

**Why.** A shift by more places than its type is wide stops the program
(Part I), so the count is checked at every such shift, and the checks a
program writes before it - a guard on a value it read - prove it as they
prove an index. Without the goal, the only way to lose the check is a
`wrapping_shl`, which turns a wrong count into a wrong value without a word,
against what the check is for; an `assert` does not help, because nothing
reads it as the shift's goal. Rejected: masking the count as Rust's release
build and Java do, which gives a value where the program means a stop; a
switch of its own, for a goal of the same kind as `+`, `-` and `*`'s.

### D7 — A question gets the facts that concern it, not merely the newest (supervisor, 2026-11-09, #1500).

The cap of 48 facts kept the newest facts of a point and dropped the oldest
without a word. A body that keeps many lists (a builder filling thirteen
fields in one loop, `sv_walk_start`) pushed two turn facts per list per loop
and lost the length facts its later reads need, though no question ever read
the facts that pushed them out (#1470, step 4).

So the cap moves from the point to the question. A point keeps up to 256
facts (newest first; past that the oldest go, and the `--bounds-trace` count
of evicted facts says so). Each question takes from them the facts connected
to its goal, nearest first: a fact sharing a name with the goal or with a fact
already taken is next, and a name that many facts share costs as many steps as
facts name it (every turn fact of a loop names that loop's turn, so the turn
alone joins every list the loop grows); among equals the newest go first, and
the first 48 are asked. Below 48 held facts all are asked (#1500). A
dropped fact can only fail to prove, never prove wrongly, so the choice is
free; the connected facts are the ones the goal can use.

*Amended 2026-12-17 (#3974):* where a goal of the line `--bounds-trace` asks
about stays open, the trace says what cut it: the parts of the goal the facts
asked do not prove (`open part`), the names of it no fact asked reads
(`nothing known of`), and where connected facts were left past the nearest
asked, how many and whether the goal follows with them (`budget`). Those
questions go to the solver itself, outside the walk's answers and the book,
so tracing changes no proof.

*Amended 2026-12-23 (#4737):* a point keeps up to 1024 facts. A type of forty
lists has forty rules, given again at each call and each loop, and past 256
the lengths a later read needs had gone. And an equation of two names, both
reached, is as near as the later of them: it brings in no further name, and it
is what joins two lists the walk has given new names.

*Amended 2026-12-23 (#4044):* a question is asked with the 32 nearest facts
first (`most_facts`), and only where they leave the check unproved and more
facts are held, once more with the 48 nearest (`most_facts_again`). A goal the
nearest facts prove costs what those cost; one that needs a farther fact still
finds it. Asking once with 48 was built and measured twice on a cold
`check --bounds scripts/drive.nika` and not taken: +16.9 % instructions
(37.60 G to 43.95 G, together with the cheap tier, which alone is flat), and
+20.0 % (38.08 G to 45.71 G) after the rounds went to the worklist, for two
operations more proved in `lower-std` and one index and one operation in
`packages/logic`. Both steps go when
[ADR-prover-graph-v1](adr-prover-graph-v1.md) §5 removes the cap with its D5.

The cost of a question stays bounded by its two asks, of 32 and of 48 facts;
selecting them is linear in the facts held. A slower walk slows every `lower-std` ([ADR-prover-checks-v2](adr-prover-checks-v2.md) D12), so the build is
measured against the binary before it: `check --bounds` of the slowest tool
file within 1.2 times its time before, and the `--bounds` figures of the
toolchain not lower at any site.

Not chosen: raising the cap (every question pays for it), a cap per root
(a goal over two roots needs both), and moving length rules beside the facts
like element rules ([ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D7): a length rule does not hold between two writes in
a method that grows the lists, an element rule does.

### D8 — A product of two unknowns is bounded by interval arithmetic (supervisor, 2026-11-10, #1516).

The walk left `xi * y[j]` open. Fourier-Motzkin reasons about linear facts only; a
product of two values neither of which is a constant is not one. The walk
bounds it beside Fourier-Motzkin by interval arithmetic: each operand's
interval is what the walk has found for it (a range check, a match on
digits, a found bound of [ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D1, D2 or D5, the operand's type when nothing
narrower is found), and the product lies between the least and the greatest
of the four products of the ends. That interval is a fact about the result
for the rest of the walk, and the overflow check of the `*` is proved when
it lies within the type (`hex_value * 16` with the value in `0..=15`,
`value * radix` with the radix in `2..=16` and the value proved below
`i64::MAX / 16`). A product whose interval is not within the type stays
checked ([ADR-prover-checks-v2](adr-prover-checks-v2.md) D2).

Decided by the supervisor as obvious under the language principles
(`docs/supervisor.md`, *Language decisions*): the answer the open question already named,
no written form.

### D9 — `x % n` is a bound.

Where `x` is not negative and `n` is a positive term, `0 <= x % n < n`; for
an unsigned `x`, always. Where the sign of `x` is not known, `1 - n <= x % n <= n - 1`
(the remainder takes the sign of `x`; recorded 2026-11-15, #1643).

### D10 — A loop that pushes once per turn adds its count to the length.

`for _ in lo..<hi { … xs.push(v) … }`, with exactly one `push` on every path
through the body and no other change to `xs`, leaves `xs.len()` larger by
`hi - lo` where `lo <= hi`.

### D11 — A length whose elements take space is below 2^60.

*Added October 4, 2026 (#383).*

```nika
let mut row = Vec[i64]()
for i in 0..<line.bytes.len() + 1 { row.push(i) }   // line.bytes.len() + 1 is proved
```

`len()` of a list, text, `Bytes`, map or set whose elements take at least one
byte is a fact of the walk: **below 2^60**, the same on every target. It is
read where the walk reads `len()`, as a callee's promise is read (ADR-prover-stated-facts-v1
D3), and a tighter bound the program gives replaces it.

**Why memory and not the language below.** Rust promises an allocation of at
most `isize::MAX` bytes, 2^63 - 1, the edge of an `i64`: that proves nothing
about `len() + 1`. The machine promises more: no target this compiler builds
for addresses more than 2^57 bytes (x86-64 with five-level paging; aarch64
2^52; wasm32 2^32). 2^60 leaves a factor of eight, and holds `x.len() + 1`,
`a.len() + b.len()` and `c.len() - w.len() - 1` inside an `i64`.

**Why one number for every target.** What a program means does not depend on
the target (ADR-037 D1), and which checks it carries should not either: a
bound per target would make `wasm32` prove products that `x86_64` checks. A
target that addresses more than 2^60 bytes reopens this.

**What it buys.** With the bound, a product of
two lengths still reaches 2^120 and stays checked; without it, nothing past a
literal offset is proved, and those are about a quarter of the overflow
checks the corpus keeps (`docs/solver-workload.md` §8.4).

### D12 — A list whose elements take no space is bounded only by how it was built.

`enum One { Only }` takes no space, and neither does a tuple or a struct of
such parts or an `Array[T, 0]`. A `Vec[One]` holds as many as `resize(n, …)`
asks for in one step, without a byte of memory, so D11 is not true of it and
is not read. Whether a type takes space is a structural walk, as whether it
compares is (ADR-204 D1). Its length is what the walk already reads off how it
was built (D1, D10): `[]` is 0, `resize(n, …)` is `n`, a `push` per counted turn
adds the count, `extend` adds the other's length; anything else leaves it
unknown, and the check stays. A run-time limit on such a list was the other
way: it would cost a check at every `resize` and `extend` of every list, to
cover a list that takes no memory.

*As built (#383, #444): the walk reads D11 as `0 <= len(x) <= 2^60` for
every `len()` whose container's elements take space, and D12's structural walk
answers *no* for a type variable, a function, or a type nothing here declares.
A proof states its goal inside ±2^62 where the type is wider: the solver
counts in `i64` and refuses on overflow, so `term <= i64::MAX` (negated, 2^63)
was never decided, and no `i64` or `u64` operation had been proved. Over the
repository's `.nika` files, the checks left standing at `aggressive` went from
551 to 442 (`docs/solver-workload.md` §8.5).*

### D13 — Every length is at most `i64`'s greatest value

The length of a list, text, `Bytes`, map or set, and the number of turns a
`for` takes, is a fact `0 <= n <= 2^63 - 1` for every proof, whether or not
its elements take space: `len()` hands back an `i64` (Part I 2.2). D11's tighter `n < 2^60` stays where elements take space. So `i < xs.len()`
proves `i + 1`, and a counter that grows by one a turn in a `for` over `xs`
is below `xs.len()` before it grows (ADR-prover-loops-v1 D13), for every element type.

**Why.** It is what the type says; leaving it out made the proof depend on
the element type for a bound that does not.

### D14 — A `std` sequence's ledger entry may state its count

A ledger entry whose result is a `Seq` may carry `ensures_count`, facts over
`count` (the number of items the sequence yields), `self` and the entry's
parameters, as `ensures` does over a result (ADR-prover-stated-facts-v1) and `ensures_each`
over each item (ADR-375 D5). The walk reads them where the count becomes a
length: the list a `collect()` written right after the producer binds, the
value of `.count()`, and the turns of a `for` over it. They hold only where
no write to `self` stands between the call and the use, as ADR-375 D5's do.

`std` states, from Rust's behaviour, which the lowering keeps:

| Entry | `ensures_count` |
| :--- | :--- |
| `str::split`, `str::rsplit` | `1 <= count`, `count <= self.len() + 1` |
| `String::chars` | `count <= self.len()`, `self.len() <= 4 * count` |
| `String::bytes` | `count == self.len()` |

Others take the entry when a program needs it. `splitn` does not yet: what
it yields for `n <= 0` is not specified.

**Why.** The count is what the producer means, like `find_all`'s positions;
an `assert(parts.len() >= 1)` would put a run-time check where none is
needed, and is checked at every call. Rust leaves `parts[0]` checked.
Rejected: an `assert` in the program; a special rule for `split` in the walk
(a fact belongs to the ledger entry that states the producer's other
promises, so a package's own sequences can state theirs the same way).

### D15 — A write to a path is learned, as an assignment to a `let mut` is.

*December 12, 2026, supervisor.*

D3 ends a fact about a path at the next write to it. The write itself is a
fact: after `self.mask = e` (or `x.f op= e`), the path holds `e`'s value, and
the walk reads the path as that value from there on, as it reads a `let mut`
after `n = e`, until the next thing D3 names may change it again. A path that
a `mut self` method writes is therefore a name of the walk in that method, not
only where the body never changes it: before the first write it holds what it
held at entry (with the type's rule, ADR-contracts-v1 D20), and after each write what
was written.

```nika
struct T { mask: i64, assert(mask >= 0) }
impl T {
    fn grow(mut self) {
        self.mask = self.mask * 2 + 1      // mask >= 0 at entry, so this is >= 1
    }                                      // the rule is proved at the end
}
```

A method that writes its type's fields is where a rule is broken and made
good again (ADR-contracts-v1 D19); a walk that forgets the path at the write proves no
rule a growing table keeps.

### D16 — An `unsafe` block is walked with what is known where it stands.

*December 12, 2026, supervisor.*

`unsafe` admits operations the compiler does not check (ADR-pointers-v1 D2);
it does not change what the safe code around it knows. The walk enters an
`unsafe` block as it enters any block: every fact about a name or a path
holds inside, the block's own writes and calls change them as D3 and D15
say, and what the block learns holds after it. A pointer changes a name only
as ADR-pointers-v1 D5 says: `raw::address_mut(place)` hands the place on to be
changed, so the facts about its root end there, as for a call that changes it
(D3). A read or write through a pointer into raw memory (D7) touches no name
of the walk. Checks and claims inside the block are proved as anywhere else
(ADR-pointers-v1 D14, D15).

```nika
fn put(mut self) -> i64 {
    self.mask = 3
    let w = unsafe { self.width() }   // self.mask is 3 here, as outside
    return w
}
```

A table's cuts, loads and rule claims stand inside the `unsafe` block that
reaches its memory; a walk that starts that block blind proves none of them.

## 3. Consequences

* The walk is a second client of the solver beside `assert` (ADR-contracts-v1), with
  queries of its own shape: more facts, mutable counters, lengths that move,
  and bounds on a list's values beside its length.
* Part III, the `optimization` paragraph (`30-nikaia-tooling.md`), gains: "every length
  is at most 2^63 - 1" and "a `std` sequence whose ledger entry has
  `ensures_count` gives a list collected from it, its `count()` and a `for`
  over it a length of which each holds" (D13, D14).
* The certificate checker and the counters of `tools/*.nika` are measured
  before and after (`scripts/proved.nika`); the gain goes into each report.
