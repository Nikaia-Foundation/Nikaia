# ADR-contracts-v1: An `assert` Is a Contract — Proved Where the Compiler Can, Refused Where It Cannot Unless the Build Says `warn`, Published Across Packages; a Struct States Its Rule With One, and `unsafe { assume(claim) }` Vouches for a Claim

**Status:** Accepted
**Date:** October 2, 2026 (D1-D17); October 19, 2026 (D18-D22), December 12 and 13, 2026 (D23, D24); October 20, 2026 (D25-D28); October 23, 2026 (D29, D30)
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** [#190](https://github.com/Nikaia-Foundation/Nikaia/issues/190)
(*`assert` is on the prelude's list and is not in `std`*); *what happens to a
claim the compiler cannot prove*; *what crosses a module boundary - `pub`
functions and methods - and what the ledger has to carry for it*, with no new
words in a signature: a written `assert` is the contract, and the compiler
recognises whether it is a precondition or a postcondition;
[#384](https://github.com/Nikaia-Foundation/Nikaia/issues/384)'s second
question, *is a field's bound an invariant of the type or a fact within one
method?*; and how a program removes a check the compiler cannot prove, where
the person writing it knows the claim holds
**Supersedes / Related:**
[ADR-testing-v1](adr-testing-v1.md) (a test is a `test` block; D2, an `assert`
in a test is its verdict; D18, a test with parameters is proved first);
[ADR-313](adr-313.md) D1 (the prelude's list);
[ADR-298](adr-298.md) and [ADR-c-boundary-v2](adr-c-boundary-v2.md) (a reserved word needs a construct);
Part I 2.2 and Part III A.2 (an overflow is unrecoverable at every build);
[ADR-010](adr-010.md) D2 (data from outside the program);
[ADR-276](adr-276.md) (a jump that carries its condition, the guard the prover reads most);
[ADR-288](adr-288.md) (a promise is what the source wrote);
[ADR-258](adr-258.md) (the four weights this is weighed by);
[ADR-270](adr-270.md) (the logic layer and the solver that decide the implications here; D19-D23, `nikaia.proofs`);
[ADR-251](adr-251.md) D4 (the ledger writes Nikaia's syntax);
[ADR-100](adr-100.md) (a consumer reads a dependency's ledger and believes it while its hashes match);
[ADR-rust-boundary-1](adr-rust-boundary-1.md) (a Nikaia piece is called from Rust);
[ADR-prover-walk-v1](adr-prover-walk-v1.md) D3 (a field is a name of the walk while nothing can change it);
[ADR-prover-loops-v1](adr-prover-loops-v1.md) (the compiler finds a loop's invariant itself; D2, a claim is asked through a loop; D9, a `let mut` binding);
[ADR-381](adr-381.md) (a pure `bool` call in a claim is a property);
[ADR-prover-checks-v2](adr-prover-checks-v2.md) (proved checks dropped at the build's request; an unchecked *mode* rejected);
[ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D6 (an index outside data reaches is proved or refused);
[ADR-cli-v1](adr-cli-v1.md) D3 (`main`'s preconditions);
[ADR-218](adr-218.md) (`unsafe` in a crate of its own);
Part I 4.1-4.2 (private fields; the anonymous constructor), Part I 6.5 (a lent
value does not change while it is lent), Part III 14.2 and 15.1

## 1. Question

**When the compiler can neither prove nor refute an `assert`, does the program
build — with the claim checked when it runs — or is it refused?**

Everything else about `assert` follows from the answer, which is why this
record holds all of it: what an `assert` is, what its condition may do, which
claims the compiler proves, what it reports, what a type may claim of all its
values, and what a program may claim without proof.

The answer cannot default, for three reasons:

* **A prover is a theory at a time.** The one the compiler has reads linear
  arithmetic over whole numbers (D8). The claims a real program makes about its
  data — *this list is not empty here*, *this state was set before this call*,
  *this index is inside that table* — are fields, matches and calls, and not
  all of them are in that theory. If an unproved claim could never build,
  those claims could not be written at all, and what is written instead is a
  `panic()` that no prover will ever look at.
* **The compiler's own sources are the first large program to want them.**
  Self-hosting moves the compiler into Nikaia a module at a time
  ([ADR-294](adr-294.md)); the invariants the Rust modules state with
  `unreachable!` move with them. Each has to become something, and the only
  thing that keeps it a *claim* — something a later prover can discharge — is
  an `assert`.
* **A language that offers proofs has to say when it has none.** A program
  whose claims were all proved and one whose claims were all checked at run
  time must not build the same way, with only a report telling them apart: a
  reader who sees `assert` could not tell whether it was proved.

The second question follows from the first: **How does a function's contract
reach a caller in another package, without syntax in the signature — and which
of what the compiler knows about a body is a promise, and which only an
observation?**

A precondition placed by its line would exist inside one package only, and
nowhere a caller cannot be seen: a `pub fn` (another package calls it), a
method, a function handed on as a value. Those are exactly the places a
contract is worth most.

Three things have to be settled together:

* **What is promised.** Languages with contracts write them in the signature —
  `requires`, `ensures`, `Pre =>`. The owner has decided against new syntax
  there: the `assert` the author already writes is the contract.
* **Where an `assert` stands is not enough to say what it is.** An `assert`
  after `let y = x - 1` is a claim about `x`; one inside `if mode == 1` is a
  claim about `x` when `mode` is 1. Placing a claim by its line would miss both.
* **A guard is not a promise.** `return 0 if total <= 0` is behaviour the body
  has today. If another package read it as a promise, a change inside the body
  would break code the author never saw — the fault [ADR-288](adr-288.md) removed for `sync`.

Two more questions use the same answer. **A rule every value of a type keeps**
— a piece starts before it ends, a cursor stays inside its buffer, a ring's
mask is its length less one — lives in the package's code as private fields
and a constructor that checks, and the compiler does not know it: every
function that uses `p.start` as an index checks again, or proves nothing.

```nika
struct Piece {
    start: i64,
    end: i64,
    assert(0 <= start && start <= end; message: "a piece ends after it starts")
}
```

**And a claim the author knows and the prover cannot show**: from an invariant
over a whole table, from the format of the input, from an argument the prover
does not make.

```nika
unsafe { assume(at < self.slots.len()) }
let s = self.slots[at]          // no check
```

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| **Ada / SPARK** | `Pre`, `Post` and `pragma Assert` are contracts; GNATprove proves what it can, and what it does not prove stays a run-time check under the assertion policy. A project may require *all checks proved* as a goal it reaches step by step | the proof is opt-in per unit, which is how large Ada code bases adopt it gradually | from memory, not checked |
| **Dafny, F\*** | every assertion is proved, or the program is not compiled; an explicit way out exists (`{:verify false}`, `admit`) | specification effort is the price of every line; loops need invariants by hand | from memory, not checked |
| **Eiffel** | `require` / `ensure` / `check` are checked at run time; which levels are on is a build setting | a contract can be switched off, so it is a test and not a promise | from memory, not checked |
| **Rust** | `assert!` is on in every profile, `debug_assert!` only in debug; nothing is proved | the check is always paid; the optimiser removes what it can see through | the reference, `std::assert!` |
| **Zig** | `assert` is checked in `Debug` and `ReleaseSafe`, and is undefined behaviour in `ReleaseFast` | the release build trades the claim for speed | from memory, not checked |
| **Ada 2012 / SPARK** | `Pre =>` / `Post =>` aspects on the declaration; GNATprove proves the callers | contracts are part of the spec, so a change is visible in the interface | from memory, not checked |
| **Weakest-precondition calculus** (Dijkstra; used inside Boogie and Why3) | the condition at a point, carried back to the entry: an assignment substitutes, a branch becomes an implication | loops need an invariant; the result can grow | from memory, not checked |

What does not transfer: Dafny's model makes the solver's reach the language's
reach. Eiffel's and Zig's build switch is what Part I 2.2 rules out for
overflow, and would make an `assert` the one check a build removes. SPARK's
model is the one that fits — the claim means the same thing whether or not it
is proved, and the proof only removes its cost.

For contracts across packages, the clause syntax does not transfer, by the
owner's decision. What does is Eiffel's **direction rule** for what a change may do, and the
**weakest-precondition calculus** — the method the verification tools use
internally to turn a claim in a body into a claim at the entry.

**A type's rule.** Eiffel and D have an `invariant` clause on the class,
holding at every public method's entry and exit, checked when the program
runs. Ada 2012 has `Type_Invariant` (at the package's boundary) and
`Dynamic_Predicate` (at every assignment). Dafny and Spec# prove written
invariants statically. In Kotlin, Java records, Rust, Go, C# and Swift the
constructor checks and encapsulation keeps the rule afterwards; the compiler
never uses it.

**A claim without proof.** Rust (`core::hint::assert_unchecked`,
`get_unchecked`), C++ (`[[assume]]`) and C (`__builtin_assume`) drop a check on
the author's word, and the reader sees where. SPARK lists every
`pragma Assume`.

## 3. Options, weighed

### Option A — proved, or the program is refused

```nika
fn first(xs: Vec[i64]) -> i64 {
    assert(xs.len() > 0)       // refused: the caller's list is not readable
    return xs[0]
}
```

### Option B — proved where the compiler can, checked where it cannot

```nika
fn first(xs: Vec[i64]) -> i64 {
    assert(xs.len() > 0)       // a precondition: proved at each call, or checked there
    return xs[0]
}
```

### Option C — always checked at run time, nothing proved

The same source as B; a check is emitted for every claim, and a proof would
never remove one.

### Option D — B, and a build option removes the unproved checks

The same source as B; `--release-fast` leaves out what is not proved.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | the common claim pays: an invariant outside the theory cannot be written | the developer works for the prover — reshapes code until it is readable, or writes `panic()` | nothing at run time | consistent, and narrow: a claim exists only where a theory does | programs written around the prover; undoing it accepts more, breaks nothing |
| **B** | the unproved claim pays one comparison, where it is reached | the compiler proves what it can and says which it could not (D6) | a proved claim costs nothing; the others cost what the program would have written as a `panic` | one meaning for every claim; Part I 2.2's *the check does not depend on a build option* | a program can stop in production on a claim nobody proved — and a build that passes says nothing about it |
| **C** | every claim pays | nothing proved, nothing reported | every claim costs | consistent with overflow today | fixes the meaning at today's implementation; a prover could never remove a check |
| **D** | as B | as B | the release build pays nothing | the one check a build removes, against Part I 2.2 | a release build runs a program whose claim is false, silently |

**B is what a claim means** (D3): proved or checked, it says the same thing,
and the proof only removes its cost. C is B without the proof, and D is B with
Part I 2.2 broken. **A is what a build does by default** (D29): a claim nobody
proved refuses the program, and the message says that not proved is not
false. A alone would leave a true claim the prover cannot show with no
recourse but deleting it, so the build may say `warn` (D30), and then B's
second row holds. The proof is the default property; a check at run time is a
choice a build states.

### Where a contract is placed, and how it crosses a package

### Option E — clauses in the signature

```nika
fn percent(part: i64, whole: i64) -> i64 requires whole > 0 {
    return part * 100 / whole
}
```

### Option F — the `assert` is the contract, placed by its line

An `assert` at the top is a precondition, one before a `return` a
postcondition; anything else is a check in the body.

### Option G — the `assert` is the contract, placed by computing back

```nika
pub fn f(x: i64, mode: i64) -> i64 {
    let y = x - 1
    if mode == 1 {
        assert(y > 0)          // published: mode == 1 → x > 1
    }
    return y
}
```

### Weighed

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **E** | every contract pays a clause | the author writes what the body already says | — | a second way to state a claim beside `assert` | a keyword is the dearest thing to take back ([ADR-276](adr-276.md)) |
| **F** | a claim after one `let` loses its contract | the author rewrites the claim in terms of the parameters | — | a claim means something different one line lower | the rule is easy to state and surprising to meet |
| **G** | a claim the calculus cannot carry back stays a check | the compiler computes what the author meant | the common case — an `assert` at the top — is computed with no work | one rule for every `assert`; F is its special case | a refactoring changes a contract without touching an `assert` — D15 warns |

**G wins on D2 and D4**, and keeps the owner's decision on syntax. Its one
cost — a contract that moves with the code computing it — is what D15 exists
for.

## 4. Decision

### What an `assert` is

### D1 — `assert` is a prelude function, and the compiler knows it.

```nika
assert(cond)
assert(cond; message: "what should have held")
```

It is a function in the sense of the language — the subject before the `;`, an
option after it — so it costs no reserved word, and it is on the prelude's list
(ADR-313 D1). The compiler recognises the call, for D2 to D9 and for
[ADR-testing-v1](adr-testing-v1.md) D2, and for its message: a false `assert`
names its line, its condition as written, and the value of each operand of the
comparison, because only the compiler knows what they were called:

```text
assertion failed at src/tally.nika:4
    assert(blank == 1; message: "an empty line is blank")
    blank is 2
```

A false `assert` is unrecoverable, as a `panic` is (Part III A.2).

### D2 — The condition of an `assert` is pure.

The condition may not pause, may not fail, and may not change anything: it is
`sync`, it does not `throw`, and it touches no place and calls nothing that
does. A condition that does is refused where it is written.

This is what makes D3 one meaning rather than two. A condition with an effect
would make the program behave differently depending on whether the check is
performed — and whether it is performed is exactly what a proof changes.

### D3 — An `assert` is a contract: proved where the compiler can, checked where it cannot.

*An `assert` claims that its condition holds whenever it is reached.* For each
one the compiler does one of two things:

| the compiler | then |
| :--- | :--- |
| **proves** the claim (D8, D9) | no check is emitted; the claim costs nothing when the program runs |
| **does not** | the program is refused, `NK1300` (D29); where the build says `unproved-claims = "warn"` (D30), the condition is checked where it is reached, and a false one is D1's failure |

**The claim means the same in both rows.** A proof only removes its cost, so a
compiler that proves more removes checks and changes nothing a correct program
does. **No build option removes a check**: debug and release programs hold the
same claims, as they hold the same overflow checks (Part I 2.2). The one
setting there is, `unproved-claims`, decides whether a program with a claim
nobody proved builds, not what the claim means.

**An `assert` and a guard say different things.** A guard — `throw … if c`,
`return … if c` ([ADR-276](adr-276.md)) — handles a case the program expects
to meet. An `assert` says the case cannot occur, and that if it does, the
program is wrong. The first is behaviour; the second is a contract, whose
breach is a defect and stops the program.

### D4 — A claim about a parameter is the caller's to establish.

An `assert` whose claim, carried back to the entry (D11), names only the
function's parameters, and that the body cannot prove on its own, is the
function's **precondition** - an `assert` at the top of the body is the
simplest case. The body assumes it. **Each call** proves it with the
arguments in place of the parameters, and a call that does is free; a call
that does not is D3's second row **at the call**, so that a refusal or a
failed check names the caller that broke the contract rather than the function
that stated it:

```nika
fn percent(part: i64, whole: i64) -> i64 {
    assert(whole > 0)              // a precondition: `whole > 0` at every call
    return part * 100 / whole
}

fn report(done: i64, total: i64) -> i64 {
    return 0 if total <= 0         // the guard proves `percent`'s precondition
    return percent(done, total)
}
```

Which claims are preconditions is computed, not read off the line (D11): a
claim carried back to the entry that names only the parameters is one. Where
the calls are in another file or package, the precondition is published in the
ledger (D14) and each call proves it or checks it; a function handed on as a
value, or one a caller outside Nikaia reaches, is refused (D16), so none of
them is an exception.

### D5 — A claim about data from outside the program is a guard's job, and is refused.

A value whose bytes someone else chose ([ADR-010](adr-010.md) D2: a socket, a
request, a database row) has no property the program can claim: its being
wrong is a case the program has to handle, not a defect. An `assert` about it
is refused with `NK1202`, saying where the value came from and naming the way
that works — a guard where it arrives, `throw BadInput(n) if n > 100` — after
which the claim is proved from the guard and costs nothing.

This is the one place D30's check is not offered, and it is what keeps D3's
line between a guard and an `assert` from blurring: a check the program needs
in order to be correct is written by the program and handled; a check that
only catches a defect is an `assert`.

### D6 — `nikaia --asserts` answers *which claims are not proved, and why*.

Beside `--sharing`, `--tethers` and `--overlaps`: every `assert` of the program
by line, and for each one how it is held —

* **proved**;
* **precondition of `f`**, proved at every call, or with the calls that carry
  a check named;
* **refused**, or at `unproved-claims = "warn"` **checked at run time**, with
  the reason: the claim is outside what the prover reads (D8, naming the part
  it could not read), or what the prover knew there and that it was not
  enough;
* **checked by the test** ([ADR-testing-v1](adr-testing-v1.md) D2);

and a count of the claims checked at run time, so that a project can watch it
fall and gate on it. The report is how a reader finds the claims that cost
something, and how the prover's progress is seen. It lists each written rule
of a type and each found one too (D22), and every `assume` (D27).

### D7 — A refutation needs a counterexample, and it refuses the program.

A claim is refuted only with **concrete values** that reach the `assert` with
the condition false, and the message shows them. There are two ways to know
that they reach it: what is known **rules the claim out**, so it is false
every time it is reached; or what is known is **exactly what reaches it** -
every name the claim depends on is pinned by a constant, a `let`, a range's
counter, a condition the prover read or a claim checked before, and nothing
it cannot see narrows which values get there (a parameter, a call's result,
a condition it cannot read, a loop that may end early) - so a model of what
is known and the claim's negation is a state the program reaches, unless it
stops or leaves before:

```text
error[NK1207]: This call breaks `divide`'s precondition `b != 0` every time it is reached.
  --> src/main.nika:12:5
   = note: Here `b` is 0.
```

It is an **error**: a program the compiler has shown to break its own
contract, with the values that do it, does not build. Fewer defects reach
production is what the language is for, and a defect proved while the
program is built is the cheapest one there is to fix.

**The cost this accepts, and its bypass.** A compiler that refutes more will
refuse, in its next version, a program the previous one built. That is
accepted: what it refuses was wrong before it was refused. For the day it
lands at a bad moment, `[build] refuted-claims = "warn"` - or
`--refuted-claims warn` for one build - builds the program, with each such
claim a warning and a check where it is reached. The default is `error`,
and the setting is part of the build's cache key.

### D8 — What the prover reads.

* **Claims:** comparisons of whole numbers built from names, number literals,
  `+`, `-`, a unary `-` and a `*` by a constant; `true`, `false`, `&&`, `||`
  and `!`. A claim outside that is D3's second row, and D6 names the part.
* **Names:** an immutable binding of a whole-number type — a parameter, a
  `let` given an integer type or a value of the shape above, and the binding
  of a `for` over a range; a `let mut` binding through its assignments
  ([ADR-prover-loops-v1](adr-prover-loops-v1.md) D9); a path of fields from
  such a name, `p.end`, while nothing can change it
  ([ADR-prover-walk-v1](adr-prover-walk-v1.md) D3). An unsigned type adds
  `x >= 0`. **`xs.len()`** of an immutable list, text or array binding is a
  name of its own: never negative, known for a literal, and in a precondition
  the argument's length. So is a pure `bool` call over such names, a property
  ([ADR-381](adr-381.md) D1).
* **Facts:** the branch an `if` is in; the condition a branch that always
  leaves has ruled out, which is exactly what `return … if c`,
  `throw … if c`, `break if c` and `continue if c` write
  ([ADR-276](adr-276.md)); a `for` over `a..<b`'s bounds; a `let`'s value; the
  function's preconditions; a type's rule where a value of the type is read
  (D20); an `assume` from where it stands (D25); and every claim proved
  before. **A lambda's body** keeps what holds around it, because a binding
  the prover reads never changes; its parameters are new names. A block whose
  bindings the walk cannot see — a `match` arm — starts with nothing.
* **Numbers are integers without a limit.** A computation that would leave its
  type aborts before any comparison sees it (Part I 2.2), so what holds of
  unbounded integers holds of the program's.

### D9 — The prover may fail to prove a true claim, and never proves a false one.

Fourier-Motzkin elimination over the facts and the claim's negation, with the
integer tightening of each derived bound: a claim is proved when every case of
its negation contradicts the facts. It gives up past a fixed amount of work,
and giving up is D3's second row. A later prover that proves more removes
checks and refusals; it never changes what a program does.

### Contracts across functions and packages

### D10 — A written `assert` is a promise; a guard is an observation.

An `assert` outside a test is part of its function's contract, whether or not
the function is `pub`: the author wrote it, so the author promised it. A guard
— a branch that leaves, `return … if c`, `throw … if c` — is behaviour, and
what the compiler learns from it is an observation about today's body.

Inside its own package the prover uses both. Across a package boundary only
promises cross: a guard's facts reach the ledger marked `inferred`, and a
consumer reads them as absent, as it reads an inferred `sync` (ADR-288 D28).

### D11 — A claim is placed by computing it back to the entry, or forward to the exit.

For each `assert` the compiler computes the **weakest precondition** — the
condition at the function's entry under which the claim holds where it
stands:

* through a `let` or an assignment, the value is **substituted** — a parameter
  changed before the claim included: `x = x + 1` turns `x > 2` into `x > 1`;
* through an `if`, the branch becomes an **implication**:
  `mode == 1 → x > 1`;
* through a guard, the guard's condition becomes the implication's other side:
  after `return 0 if x < 0`, a claim `c` carries back as `x >= 0 → c` — weaker,
  so no caller pays for the guard;
* **a call is a claim of its own**: the callee's precondition, with the
  arguments in place of the parameters, stands at the call as an `assert` of
  it would, and is carried back the same way where the body cannot prove it.
  So `half(x)` calling `percent(1, x - 2)` has the precondition `x - 2 > 0`,
  and the caller that passes `2` is the one told (D7, D17), with the
  `assert` in `percent` it came from. A call that can come back to the
  function, directly or through others, is not carried back: recursion would
  grow the precondition by one claim a turn. It is proved or checked where it
  stands.

An `assert` at the top of the body is the case where nothing is computed. If
the result names only the parameters — and, for a method, the receiver's
public fields — it is a **precondition**. A claim about the value a `return`
hands back, carried forward to every exit, is a **postcondition** (D13).

### D12 — Where the calculus stops, the claim is a claim in the body.

The claim stays D3's claim where it is, and is not published, when
between the entry and the claim there is

* a **loop** that changes a name the claim reads: the claim is asked through
  the loop, whose invariant the compiler finds
  ([ADR-prover-loops-v1](adr-prover-loops-v1.md) D2), and is not carried back
  past it;
* a **call** whose result the claim reads and whose ledger has no
  postcondition for it;
* a value from **outside the program** (D5), or an effect;

or when the result is **outside what the prover reads** (D8),
names something the caller cannot see (a private field of a `pub` method's
receiver), or is larger than a fixed bound counted in terms, so that whether a
claim is published does not depend on the machine ([ADR-270](adr-270.md) D4).
`--asserts` says which.

### D13 — A postcondition is what holds at every exit.

An `assert` that names the value a `return` hands back — directly before
`return v`, or computed forward to it — and otherwise only parameters, states
a postcondition of that exit. The function's **published** postcondition is
what holds at **every** exit: at the others the compiler proves it or checks
it there, as any claim. A guard's early `return 0` is an exit like any other,
so a postcondition `result >= 0` is proved there from the `0`.

### D14 — The ledger carries promises, observations and their origin.

A function's ledger entry gains

| key | holds |
| :--- | :--- |
| `requires` | the published preconditions, in Nikaia's syntax over the parameters ([ADR-251](adr-251.md) D4) |
| `ensures` | the published postconditions, over the parameters and `result` |
| `inferred` | what guards showed, for the package's own prover; a consumer reads it as absent |
| `from` | for each `requires` and `ensures`, the `assert` it was computed from, by line |

Nothing else changes about how a ledger is believed: it carries the hash of
every source it was derived from (ADR-100 D3), so a changed contract makes
every caller be checked again.

### D15 — A contract that changes in the breaking direction warns its author.

The build compares each published contract with the **committed** ledger and
decides the direction with the logic layer ([ADR-270](adr-270.md)): does the
old condition imply the new one, or the new one the old?

| change | callers | the build |
| :--- | :--- | :--- |
| a precondition **added or strengthened** | may now stop where they did not | warns |
| a precondition **weakened or removed** | unaffected | says nothing |
| a postcondition **weakened or removed** | their proofs can fail | warns |
| a postcondition **added or strengthened** | unaffected | says nothing |

Where the implication can be neither proved nor refuted, the build warns. The
warning names the function, the old and the new condition, and the `assert`
or the line of code that moved it — which is the case D11 makes possible: a
`let y = x - 1` changed to `x - 2` changes `x > 1` to `x > 2` without
touching the `assert`. Committing the new ledger acknowledges it, and the
warning is not repeated (ADR-288 D32's mechanism).

### D16 — A function with a precondition has one body, and every way in proves it or is refused.

* The function is emitted **once**, its body assuming the precondition. Every
  call calls that body: free where it proves the precondition; where it does
  not, the build refuses it (`NK1300`, D29), or at `unproved-claims =
  "warn"` the call checks it where it stands (D4), never a second entry. A
  call that can check it with its arguments in place does so; one with an
  argument the prover does not read (a call's result among them) binds its
  arguments to the parameters first and checks it over those. A copy made
  per type checks at the top of its body.
* A call in **another file of the package** is held to the precondition the
  ledger publishes (D14) as a call in the same file is: the precondition at
  the call is a claim of the program. A call into **another package** is
  proved at the call or checked there. A published precondition that does not
  read back as a claim the prover reads is a claim of the program not proved.
* A function with a precondition **taken as a value** is refused (`NK2711`): a
  call through the value is one the compiler does not see. Called in a lambda,
  the call is seen.
* A function with a precondition that **a caller outside Nikaia reaches** - a
  `pub extern fn` C calls - is refused (`NK2710`): the message names the guard
  to write, the condition checked in the function and the failure handed back
  in its result. A function the Rust host calls states its failure in its
  result for the same reason.
* A method is called through its type's ledger entry as a free function
  through its own. A method of a trait's implementation has no precondition:
  a call through the trait does not know it (§6).

**Rejected:** two entries, a checked one for every caller the compiler cannot
see and an unchecked one, the body. Once every way in is seen or refused, no
caller needs the checked entry.

### D17 — A failure names both ends.

A precondition computed back (D11) means little to a caller as a bare formula.
A failed check at a call says the computed condition, the `assert` it came
from and its line:

```text
src/main.nika:12: the program stopped: assertion failed
    precondition of `f`: mode == 1 → x > 1
    from assert(y > 0) at src/lib.nika:4
```

The same pair is what D14's `from` keeps and what `--asserts` prints.

### A type's rule

### D18 — A struct states its rule with an `assert` after its fields.

An `assert(claim; message: …)` in a struct's body, after its fields, is the
type's **invariant**. Its claim reads the struct's fields by name and paths
from them (`c.len()`), `comptime` values and literals, and is pure (D2). A
struct may write several; each is a rule of its own, with its own message. No
word is added: as for functions, a written `assert` is the contract, and where
it stands says what it is a contract of.

**Rejected:** `invariant` as a reserved word (Eiffel, D), a word taken from
every program's names for a contract `assert` already writes; the `assert`
after the struct's closing brace, a line that reads as a statement standing
loose among items; no rule at all, since encapsulation, a field's facts
([ADR-prover-walk-v1](adr-prover-walk-v1.md) D3) and preconditions reach one
function at a time, and a rule every function of a type relies on would be
restated in each, or the check would stay.

### D19 — The rule holds wherever a value of the type can be seen.

It is established:

* by every **construction** - a struct literal, a `with` copy, the anonymous
  constructor's result;
* at the **end of every method that changes the value** (`mut self`), at each
  `return` and each `throw`;
* after **every write to a field** from outside a method of the type: a `pub`
  field written anywhere, a private one written by the package's code.

Inside a method that changes the value the rule may be broken for a while; it
must hold again when the method ends. Each of these points is a D3 claim:
proved where the compiler can, refused or checked where it cannot, so a type
pays for a check only where its own rule is not proved, and a type that writes
no rule pays nothing. A failure names the rule's message, the point that broke
it and the type.

### D20 — Where the rule holds, it is a fact.

Wherever a value of the type is read - a parameter at entry, a binding after
its construction, a field of another value, an element taken from a list,
`self` at a method's entry - each of its rules is a fact of the walk and of
the prover (D8) over that value's field paths, for as long as
[ADR-prover-walk-v1](adr-prover-walk-v1.md) D3 keeps a fact about them.

### D21 — Where no rule is written, the compiler may find one.

For a struct whose fields are private, the compiler searches for claims over
those fields that every construction in the package makes and every method of
the package keeps, with the strategies ADR-prover-loops-v1 uses for a loop, under the
build's counted budget. A rule it finds is used as a fact as D20 says, only once
it is proved with its certificates, and is kept in `nikaia.proofs` with what
found it. A found rule is never checked when the program runs, never published
in the ledger as a promise to other packages, and never a refusal: where it
cannot be found, nothing is lost but the proofs it would have given. Only a
written rule is part of the type's contract (D14).

**Rejected:** only found rules. No annotation, but a rule nobody wrote can
disappear after an edit in one method, and the checks it removed come back
elsewhere without a word in the source. So a found rule stands beside a
written one, never in its place.

**What the book keeps of a type** is the set of rules that held, under the
file, the type, the walk that searched (the pre-walks over fields and returns,
or the proof) and the digest of the type's candidates. Where the book holds
that set for the same walk and the same candidates, the search starts from it
alone and checks it as it checks any candidates: every method must keep every
rule of it, and a rule one breaks is dropped. What remains is inductive, so
nothing unproved is used, and it is what a search from every candidate found.
Where the book holds no set for a type the walk searches, the walk is a trial:
it searches from every candidate, is taken back, and is done again from what
it kept, so that one build asks what every build after it asks and the book it
writes is its fixpoint (ADR-270 D19). A rule that became true only through an
edit of a method's body is found again by `--search-unproved` or once the
candidates change, as a loop invariant the book holds is
(ADR-prover-loops-v1 D4). The rule set's place in the book ends in the digest
in hex, as Base85N's alphabet holds `/`.

**The `index` and `result` candidates are read off what the program asks**,
not formed of every pair of fields. `index a b` (every value of `a` is a
position of `b`) and `result m b` (`m` hands back a position of `b`) are
candidates only where a value that flows from `a`, or from what `m` hands
back, is used as a position of `b`: in `b[i]`, or as the position argument of
a method of `b` (`swap`, `remove`, `insert`, `truncate`, `swap_remove`,
`set`). The flow follows locals, assignments into fields, what a body hands
back and the arguments of calls, to its closure. A pair nobody indexes with
proves nothing, so dropping it loses no proof, and the search checks far fewer
rules. The `index` rule of a list below itself stays a candidate in any case:
it bounds the values read off the list, which an addition or a field set from
them needs.

**A `pair` rule's loop invariant** is a moving hole `(i, v)` only where the
loop writes `a` or `b` itself; where only methods of the type called in the
loop change them, each keeps the rule whole at its exit, and whole is the
invariant (ADR-prover-loops-v1 D5). A `pair` rule lost in a round where other
rules were lost too is asked again in the next round, since the loss may come
only from those others.

**Which rules a body is given.** A body's check is given only the rules over
names it reaches (its own fields, the fields of what it reads, the list a
result it hands back is checked against); a body that hands `self` on, or
builds or reads locals of the type, is given all. A proof walk is given the
rules over the names its body reaches. A found rule holds of every value of
its type, so a proof walk gives it also of a value a body reads out of a list:
a name a `for` binds over a list field of a value of known type, or a `let`
binds to one element of it, once and not `mut`, gets the rules of its type
where it is bound.

**A field is a value of its type.** A type's lists may be filled through a
field of another type's value (`self.gauss.bits.push(x)`). The rules of a type
are given also of a field that holds a value of it (`self.gauss`), at most
three fields down from `self`, a parameter or a local. Each write through such
a field is checked where it stands. Lists filled one after the other may break
a length rule in between, as a method of the type may; the rule is asked for
where the body is left, at each end of a loop's turn, and where the value is
handed on. A path is read with the type each field has; past a field of an
unknown type it drops the rules of every field of that name.

**A list assigned as a whole** (`self.size = size`) counts as a change of its
length, asked for where the body is left. So is a rule that bounds its
elements by another list's length (below); no other rule over its elements is
a candidate.

**Which lists are of one length** is guessed twice: each list beside the
first of the lists one method grows, and beside the first that grows in the
same blocks. The second guess is needed where one method fills lists of
several lengths. Both are candidates only.

**A failure nobody catches leaves the body** as a `throw` does, so a found
rule is asked for there too: at a call, a wait or a part of a text that can
fail with no `catch` of the body around it, at the head of a loop whose step
can fail, and at the end of a block whose `let` holds a value with a cleanup
that can fail.

**The rows of a flat list**, the kind `span`. For two lists of whole numbers
`a` and `b` of one length and a list `by`, it says of each `k`: `b[k] <= 0`,
or `0 <= a[k]` and `a[k] + b[k] <= by.len()`. A row of no items may start
anywhere, since nothing reads it.

- **A candidate** only where a function reads `by` from `a[k]` on, `b[k]` items,
  and every literal builds `a` and `b` empty.
- **Asked for** where control leaves a body, where the value is handed on, and
  at each end of a loop's turn, as a length rule is. A row already there keeps
  it while `by` does not get shorter; a row pushed or written is asked for with
  its values. In between a body may break it.
- **Given** where `a` and `b` are read at one index. Read at two different
  indexes they say nothing together.

**A rule over elements may break inside a body.** This holds of a rule that
keeps each element of `a` below the length of another list `b` (the kinds
`index` and `capped`).

- **Where**: in a body that assigns `a` or `b` as a whole, or puts a value into
  `a` and grows `b` after it (`self.pending.push(self.start.len())`, then
  `self.start.push(v)`). In every other body the rule is asked for at each
  write.
- **What is known in between** is a fact like any other: a statement that
  changes one of the lists takes it away. An empty list has the rule. A list
  handed on by its name brings what is known of its elements.
- **Asked for** where a length rule is: where the body is left, at each end of a
  turn of a loop that writes one of the lists, and where the value is handed on.
  A loop entered while the rule is broken loses it.
- **Not** of a value whose exits nobody asks (a local another body cannot see):
  a list of it assigned as a whole drops the rule. An order (`ascending`), a
  `pair` and a rule of inner lists are still no candidates past such an
  assignment.

**A written field is named with its type** where that can be read off the
source: through an item of a list, a value of a map, a call's result or a part
of the tuple it gives, and a `match` whose arms give one type, those that leave
aside. So `at` of an `Other`, written in another file, does not end the rules
over `Walk.at`. Where the type cannot be told, the rules of every field of that
name go.

### D22 — `--asserts` shows both.

`nikaia --asserts` lists each written rule with the points that are checked
and why, and each found rule with what found it, so a rule that stopped being
found after an edit is visible where its proofs went.

### D23 — A generic struct states its rule as any struct does.

A struct with type parameters (`struct Table[K, V]`) writes its rule as D18
says, and D19-D22 apply unchanged. The claim is checked once, against the
generic definition: it may read a field whose type names no parameter
(`mask: i64`), a path that is the same for every argument (`slots.len()` of a
`Vec[K?]`), and what the struct's own bounds offer for a field of a
parameter's type. Each point D19 names is proved or checked once, in the
generic method or construction, so the rule holds for every argument the
type is given, and D20 makes it a fact in every instance. The rule is part of
the generic type's contract, not of an instance's.

```nika
struct Table[K, V] {
    slots: raw::PointerMut[Slot[K, V]]
    mask: i64
    items: i64
    assert(mask >= 0 && mask < (1 << 40); message: "the mask is a power of two minus one")
    assert(items >= 0 && items <= mask + 1; message: "no more items than buckets")
}
```

### D24 — Inside a method that changes the value, the rule is a candidate for every loop's invariant.

In a `mut self` method a loop may change the fields, directly or through the
type's own `mut self` methods. Each such call ends with the rule holding (D19),
so the rule is the invariant such a loop most often keeps. The compiler tries
each of the type's rules, over `self` and over every binding of the type the
loop changes, as a candidate loop invariant (ADR-prover-loops-v1): proved at the loop's
entry and kept by every turn, it is a fact at the head of each turn and after
the loop. Where it is not kept - the body breaks the rule and leaves it broken
at the end of a turn - nothing is assumed, and the walk forgets the fields.
The rule may still be broken inside a turn, as D19 allows inside the method.

```nika
fn settle(mut self) {
    let mut done = false
    while !done {                 // mask and items keep the rule at each turn
        done = self.step()        // step is mut self: the rule holds after it
    }
    self.items = 0                // proved: 0 <= mask + 1
}
```

### A claim the program vouches for

### D25 — `assume(claim)` inside `unsafe` is a fact from where it stands.

`assume(claim)` and `assume(claim; message: "…")` are written only inside an
`unsafe { … }` block; outside one they are refused (`NK1294`). From where it
stands, the claim is a fact for the prover as a proved `assert` is: the checks
that follow from it are proved and dropped as the build's `optimization`
switches say. The claim is read as an `assert`'s is (Part III 14.2): it changes
nothing, and a condition that could is `NK1194`. Data from outside the program
may be its subject, unlike an `assert`'s (`NK1202`, D5): vouching for it is
what `unsafe` says.

**Why.** The person who knows the claim states it once, where the reader of the
program sees it, and the word `unsafe` marks the one place that has to be right.
A fact the prover takes is the same whether it was proved or vouched for, so
nothing else in the compiler changes.

**Rejected:** `assume` without `unsafe` (nothing would mark the place that can
break the program silently); a name of its own (`trust`, `unsafe_trust_me`):
`assume` is the word SPARK, Dafny, C++ and Rust's `assert_unchecked`
documentation use for the same thing; a build switch that drops every unproved
check (Swift's `-Ounchecked`), rejected by ADR-prover-checks-v2 for changing
what every program means unasked, where an `assume` changes it at one written
place.

### D26 — It is checked in every build that drops no checks, and believed in one that does.

In a build with `proven-bounds-checks:keep` and `proven-overflow-checks:keep`,
an `assume` is checked as an `assert` is, and a false one stops
the program (A.2). In a build with either at `remove`, the default
([ADR-prover-checks-v2](adr-prover-checks-v2.md) D11, D15), it is not checked: it lowers to
`core::hint::assert_unchecked`, and a false claim is undefined behaviour - the
program may read past the end of a buffer, or compute anything, without
stopping.

**Why.** A build that keeps its checks, and every test run in such a build,
finds a wrong `assume` the way it finds a wrong `assert`; only a build that
drops checks takes the risk, and the risk was asked for in the source with
`unsafe`.
This is Rust's `assert_unchecked`, checked in a debug build, with Nikaia's
switches in place of debug assertions, which no Nikaia build has (ADR-002 D5).

**Rejected:** always checked (that is `assert`); never checked, in any build
(a wrong `assume` would then be found only as a corrupted result).

### D27 — `std` assumes nothing, and every `assume` is listed.

An `assume` in `std`'s Nikaia is refused (`NK1295`): `std`'s `unsafe` lives in
the small crates of ADR-218, each listed. `nikaia check --asserts` lists every
`assume` of the package, beside its `assert`s and the rules of its types.

**Why.** What a program relies on without proof has to be found in one place by
whoever reviews it, as SPARK lists every `pragma Assume`.

### D28 — A believed claim's arithmetic is exact.

Where the claim is believed, its `+ - *` are lowered as arithmetic that does
not overflow (Rust's `unchecked_add`, `unchecked_sub`, `unchecked_mul`): a claim
whose arithmetic would overflow is false, and a believed false claim is
undefined behaviour already. Wrapping would make such a claim say something
else; widening would cost instructions the claim exists to save. A checked
claim keeps its checks.

### A claim nobody proved

### D29 — An `assert` not proved is refused, `NK1300`.

An `assert` the compiler does not prove refuses the program, `NK1300`:

* a claim it would check when the program runs, a struct's rule at a point
  where it holds (D19) included;
* a function's precondition (D4) that a call the build sees does not
  prove: the claim is told with the number of such calls.

The message says that not proved is not false: the compiler could not show
the claim from what it knows where it stands. It names why, as `--asserts`
does.

Not asked: a precondition of `main`, which is checked where the words arrive
(ADR-cli-v1 D3), as a guard for data from outside the program; a claim in a
`test`, the test's verdict ([ADR-testing-v1](adr-testing-v1.md) D2, D18); an
`assume`, which the program vouches for (D25); a claim about data from outside
the program, refused already (`NK1202`, D5). An index or an overflow the
compiler does not prove is not a claim the program wrote: it keeps its check,
as the language promises (Part I 2.2), except an index whose value depends on
data from outside the program, which is proved or refused, `NK1302`
([ADR-prover-refusals-v1](adr-prover-refusals-v1.md) D6).

**Rejected:** a warning by default, `error` on request (a program would still
build with claims nobody proved, and the default is what people judge a
language by); a new word for a proved claim (`prove`, `verify`), keeping
`assert` as a run time check (`assert` is the word every reader knows; that the
compiler proves it is what the language adds, not a reason for a second word);
refusing every claim the compiler does not prove, with no way out (the prover
is incomplete, D9: a true claim it cannot show would make a correct program
unbuildable, with no recourse but deleting the claim, which is worse than
checking it).

### D30 — `unproved-claims = "warn"` builds it, the claim checked.

`[build] unproved-claims` is `error`, the default, or `warn`;
`--unproved-claims` overrides it for a single build. At `warn` each `NK1300`
is a warning, and the claim is checked where it is reached and stops the
program when it is false. The choice is part of the build's cache key, as
`refuted-claims` is (D7). The check sees no switch: it reports every claim it
did not prove, and the build decides the severity.

A program does not have to rewrite a claim as a guard to build at `warn`: the
compiler emits the check.

## 5. Consequences

* **An `assert` builds where it is proved.** One not proved is `NK1300`, or a
  check at `unproved-claims = "warn"` (D29, D30); an impure condition is
  refused where it is written (D2), `NK1202` is D5's refusal and `NK1207` is
  D7's. `NK1203` and `NK1204` are not issued.
* **The cost a build at `warn` accepts:** a program can stop in production on
  a claim nobody proved. It is the cost a `panic()` in the same place would
  have had, it is listed by D6, and the claim it comes from is one a later
  prover can remove. A program's manifest says `warn` where it is read.
* **The compiler's own invariants can be written as claims.** A Rust
  `unreachable!` or `assert!` that moves to Nikaia with its module becomes an
  `assert`, and D6 lists which of the compiler's own claims are still checked —
  a work list for the prover, taken after the move rather than before it.
* Part III 14.2 states D1-D30, 15.1 names `assume` beside a call into C as
  what `unsafe` is written for, and the code table has `NK1294`, `NK1295` and
  `NK1300`; no build removes an `assert`, and there is no flag that keeps one
  (D3).
* **A `pub` function's contract crosses the package boundary** with no new
  syntax, and its callers prove it or check it at the call.
* **Writing an `assert` in a `pub` function publishes something.** Most of the
  time that is exactly what it says — the function needs it — and where it is
  not, it is visible: in `--asserts` (*precondition of `f`*), and in the
  ledger's diff in review.
* **A contract can move without its `assert` moving** (D11). D15 is what makes
  that safe, and its warning can suggest the explicit form: *write
  `assert(x > 1)` at the top of `f` to state it*.
* Computing a claim back is substitution, which the prover already does at a
  call (D4); the frontend grows by that walk, and the logic layer
  ([ADR-270](adr-270.md)) is unchanged.
* `std.contracts` can carry `requires` and `ensures` for `std`'s own
  functions, which is where most of the facts an everyday program needs would
  come from.
* A Nikaia program may be written in a safe and an `unsafe` variant;
  `benches/brc` measures both.

## 6. What this does not decide

* **A mark on one claim that it is checked by design**, so that a build at
  `error` accepts that one. Nothing needs it yet that the switch does not
  cover.
* **Claims over text, lists, fields and calls** beyond `len()`: the prover
  grows a theory at a time, each by its own record.
* **The checks nobody writes.** An index, an overflow and a division by zero
  are claims of the same kind as an `assert` that nobody wrote, and D3's table
  is written so that it can hold for them without a new rule. This record
  decides nothing for them: which of them a proof drops is
  [ADR-prover-checks-v2](adr-prover-checks-v2.md)'s, and which refuse a build,
  a package's *all checks proved* (`unproved-checks`) among them, is
  [ADR-prover-refusals-v1](adr-prover-refusals-v1.md)'s.
* **An `assert` only for development.** A condition too expensive to check in
  production wants a second name, not a build option on this one. Added when a
  program needs it.
* **Whether a computed precondition must be written explicitly.** The owner
  keeps it open: a later record may require a claim computed back through code
  (D11) to be restated as an `assert` at the top. D15's suggestion is the
  bridge.
* **Contracts on traits** and what an implementation may change: Eiffel's
  rule — weaken the precondition, strengthen the postcondition — is the
  expected answer, decided with the first trait that carries one.
* **Loop invariants.** Decided by [ADR-prover-loops-v1](adr-prover-loops-v1.md).
* **Claims about a receiver's private state** across a package boundary are
  not published (D12); a type's written rule is its contract (D18, D21).
* **Interprocedural facts beyond contracts** — what a caller's arguments make
  known inside a callee — are not decided here.
* **A rule in an `impl` block**, beside or instead of the struct's own - not
  excluded; asked if a type needs a rule its fields alone cannot state.
* **Rules of an `enum`** and of its variants.
* **A rule relating two values** (`p.end <= b.len()`): a precondition's (D4),
  not a type's.
* **Found rules over `pub` fields**, which code outside the package changes.
