# ADR-match-coverage-v1: A `match` Is Complete When Every Value Reaches an Arm, Looked at Through Every Level of Its Patterns

**Status:** Accepted
**Date:** December 5, 2026
**Answers:** whether `NK1151` judges a `match` by the variants its arms name at
the top, or by the values its nested patterns take, boxed parts included; and,
if by the values, how far that judgement goes (#3280)
**Supersedes / Related:**
[ADR-patterns-v1](adr-patterns-v1.md) D19 (a `match` covers every case, `NK1151`; a guarded arm
covers nothing): this record restates what "every case" is.
[ADR-246](adr-246.md) D5 items 1 and 4 (an arm that looks into a boxed part
covers no variant on its own): this record replaces that sentence.
[ADR-357](adr-357.md) D1, D5 (a `match` over the error types that can arrive):
unchanged.
[ADR-258](adr-258.md) (the four weights the options are weighed by).

## 1. Question

Does a `match` count as complete when every **variant** is named at the top of
some unguarded arm, as `NK1151` asks today, or when every **value** of the
subject's type reaches an unguarded arm, judged through every level of the
arms' patterns, the parts of a boxed part included?

The direction is not in doubt: a `match` should be judged by the values it
takes (section 3, option C). What needs deciding are five questions inside that
direction, C1-C5, each of which changes what a program writes or what the
compiler says.

Today's rule answers wrongly in both directions once a pattern nests:

```nika
enum Kind { Small(i64), Large }
enum Shape { Leaf(i64), Tagged(Kind) }

fn size(s: Shape) -> i64 {
	return match s {
		Shape::Leaf(n) => n,
		Shape::Tagged(Kind::Small(n)) => n, // Tagged(Large) reaches no arm
	}
}
```

`NK1151` takes `Shape::Tagged` as named and accepts the `match`; `rustc` then
refuses the code it became, and the program gets an internal compiler error
(`NK1343`, "non-exhaustive patterns: `&Shape::Tagged(Kind::Large)` not
covered").

```nika
enum Expr { Num(i64), Add(Expr, Expr) }

fn first(e: Expr) -> i64 {
	return match e {
		Expr::Num(n) => n,
		Expr::Add(Expr::Num(n), _) => n,
		Expr::Add(Expr::Add(_, _), _) => -1,
	}
}
```

Every value reaches an arm, but the two `Add` arms look into a boxed part,
cover no variant on their own (ADR-246 D5), and the `match` is refused with
`NK1151` ("doesn't handle `Expr::Add`"). The program writes an `else` that is
never taken, and loses what `NK1151` is for: a new variant of `Expr` no longer
shows every `match` that needs to know.

Both were run on the compiler of December 5, 2026 (0.0.1623). The second is the
shape a compiler, a simplifier or a checker written in Nikaia is full of, and
the parser's move into Nikaia (#557) will write many of them.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| OCaml | Judges every level; a missed value is warning 8 with an example ("Here is an example of a case that is not matched: `Tagged Large`"); an arm no value reaches is warning 11, an alternative of an or-pattern no value reaches warning 12; a catch-all over a variant type is a "fragile match", warning 4, off by default. Guarded arms cover nothing. Integer and character literals are never complete without a catch-all. | The matrix algorithm (Maranget, *Warnings for pattern matching*, JFP 2007); exponential in the worst case, linear on real programs. | from memory, not checked against a current release |
| Rust | Judges every level; a missed value is an error (E0004) naming up to three missing values as patterns; an arm no value reaches is the `unreachable_patterns` warning. Integer and `char` ranges count: `0..=255` covers `u8`. Guarded arms cover nothing. An enum of another crate marked `#[non_exhaustive]` needs a catch-all outside its crate; an unmarked one is closed, and a new variant breaks its users. | The same algorithm ("usefulness"); the same cost profile. | from memory, not checked against a current release |
| Haskell (GHC) | Judges every level; a missed value is a warning (`-Wincomplete-patterns`, on with `-Wall`) and raises at run time; redundant equations warn (`-Woverlapping-patterns`). Guards are reasoned about where they compare with literals or test constructors. | Lower Your Guards (Graf et al., ICFP 2020). | from memory, not checked |
| Swift | Judges every level of enum payloads and tuples; a missed value is an error. An enum of a resilient library is open: a `switch` over it needs `@unknown default`, which warns when a known case is missing. | Space subtraction. | from memory, not checked |

What does not transfer: Haskell's laziness and its run-time miss (a Nikaia
`match` has none). What transfers whole: the matrix algorithm, the guarded arm
that covers nothing, the missing value written as a pattern, and the question of
another package's enum growing. Rust's own check cannot be borrowed, because it
does not see through the box the compiler writes (ADR-246): an arm that looks
into one is lowered as a guard, which `rustc` takes as covering nothing.

## 3. Options, weighed

### The direction: A, B, C, D

* **A — keep the variant rule.** `else` wherever a pattern nests; the first
  example stays an internal compiler error.
* **B — count a box arm whose inner pattern is irrefutable.** Helps neither
  example; a third rule beside the two of A.
* **C — judge every value, through every level**, a boxed part like any other
  part.
* **D — leave nested coverage to `rustc` and translate its E0004.** Works
  where no type holds itself, and fails exactly where a box was written, so the
  rule a program meets depends on something it does not write.

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | Every nested `match` pays an `else`, and a new variant is silent there. | The developer finds the missed case by testing. | None at run time. | The top level is this compiler's, the levels below `rustc`'s, answered as an internal error. | Already wrong: the first example is reachable. |
| **B** | Pays only for irrefutable inner patterns. | Half. | None. | A third rule. | Cheap to undo, and unnoticed. |
| **C** | Nobody pays: a complete `match` is written as it is. | One algorithm in the checker. | None at run time; compile time grows with arms times depth. | One rule at every level, box or not. | A `match` judged complete wrongly is caught by `rustc` below where no arm became a guard. |
| **D** | As A wherever a box is. | As C without boxes. | None. | The rule depends on a box the program does not write. | The message is `rustc`'s, translated. |

C is taken; D4 decides it, as Part I 4.4 promises that a type which holds
itself is "built, read, matched and assigned as the type it declares". The rest
of this section is C's five questions.

### C1 — What a literal and a range cover

```nika
match level {          // level: u8
	0 => "off",
	1..=254 => "dim",
	255 => "full",     // complete?
}
match c {              // c: char
	'y' | 'n' => 1,
	else => 0,         // needed: two characters do not span the type
}
```

* **C1a — Only a name, `_` or `else` completes a number, a character or a
  text.** Literals and ranges cover themselves; the first `match` needs an
  `else`. (OCaml.)
* **C1b — Integer and character ranges count.** Literals and ranges together
  complete the type where they span all of it; text and floating-point numbers
  never. The first `match` is complete. (Rust.)
* **C1c — As C1b, and a range that is written is checked against the type**:
  `0..=300` over a `u8` is refused as a range the type cannot hold.

| | D1 | D2 | D3 | D4 | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **C1a** | The program that spans a small type pays an `else` that is never taken. | The developer writes it. | None. | `bool` is completed by its two values (D19), `u8` by none of its 256: two rules for finite types. | An `else` too many; harmless. |
| **C1b** | Nobody. | The checker keeps intervals per type. | None. | Every finite type is completed by its values, `bool` included. | A wrong interval accepts a `match` `rustc` then refuses, which the lowering's own check sees first. |
| **C1c** | As C1b. | More checker work, a new refusal. | None. | Adds a rule about ranges that is not about coverage. | Belongs with the range rules of ADR-patterns-v1 D28, not here. |

**Recommended: C1b.** C1c is a separate question (section 6).

### C2 — What a guard covers

```nika
match n {
	x if x < 0 => "negative",
	x if x >= 0 => "not negative",   // every value is taken; complete?
}
```

* **C2a — A guarded arm covers nothing** (ADR-patterns-v1 D19, unchanged). The
  `match` above needs an `else`.
* **C2b — Complementary comparisons of one name with one constant count**
  (`< c` with `>= c`, `== c` with `!= c`); every other guard covers nothing.
* **C2c — The checker reasons about guards over literals and constructors**
  as GHC does, a guard calling a function covering nothing.

| | D1 | D2 | D3 | D4 | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **C2a** | The rare `match` split by a guard pays an `else`. | The developer writes it, and `NK1151`'s note says why. | None. | One rule: a guard is opaque, as a function call is. | An `else` too many. |
| **C2b** | Pays less, but the edge of "complementary" is a rule to learn: `x < 0` with `x > -1` is complete and not recognised. | Some checker work. | None. | A guard is opaque except for a list of shapes. | A `match` recognised wrongly is refused by `rustc` below: the lowering writes guards as Rust guards. |
| **C2c** | As C2b, larger. | Much checker work. | None. | As C2b, with a longer list. | As C2b. |

**Recommended: C2a.** A guard that splits the values by comparison with constants
is written as range patterns, which C1b then completes where they span the
type. The note of
`NK1151` says that a guarded arm covers nothing, where the missing value is one
a guarded arm would have taken.

### C3 — An arm no value reaches, and an `else` that is never taken

```nika
match e {
	Expr::Num(n) => n,
	Expr::Add(a, b) => 0,
	Expr::Add(Expr::Num(0), b) => 1,   // no value reaches it
	else => -1,                        // never taken
}
```

The algorithm of C answers both as a by-product.

* **C3a — Say nothing.** An unreachable arm stays a silent mistake; a
  never-taken `else` is accepted and not lowered (today's rule for an `else`
  after every variant).
* **C3b — A warning for an arm no value reaches**, naming the arm above that
  takes its values; a never-taken `else` is accepted silently.
* **C3c — A warning for both**, the `else` included: an `else` after complete
  arms says "never taken; a new variant would land here silently".
* **C3d — An error for an unreachable arm**, a warning for the `else`.

| | D1 | D2 | D3 | D4 | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **C3a** | The program with an arm in the wrong order pays with a wrong result found at run time. | The developer finds it. | None. | `NK1151` judges coverage and stays silent on its mirror. | A real defect, unreported. |
| **C3b** | Only the wrong program pays. | The compiler says it. | None. | Coverage and reachability from the same judgement. | A false warning would be a checker defect; the arm is named, so it is checked by reading. |
| **C3c** | Also pays the program that wrote `else` on purpose as a guard against the future, which C4 makes the norm for another package's enum. | As C3b. | None. | Collides with C4b's required `else`. | Noise where the `else` is deliberate. |
| **C3d** | A refactoring that leaves a dead arm for a moment stops the build. | As C3b. | None. | Rust and OCaml both warn; an error is stricter than the field for no gain in safety. | Blocks builds over a harmless arm. |

**Recommended: C3b**, a new warning code, staged as every new refusal of our
own code is: the compiler's own sources pass it first. The never-taken `else` is
C4's question, which warns about it (C4e).

### C4 — An `else` over an enum, and an enum of another package

A `match` that names every variant learns of a new one by `NK1151`; one that
ends in `else` does not. And an enum a package exports can grow in its next
version, which breaks every complete `match` over it in other packages.

```nika
// in package `shapes`, version 1.1 adds Shape::Ring
match s {
	shapes::Shape::Leaf(n) => n,
	shapes::Shape::Tagged(k) => size(k),   // complete against 1.0
}
```

* **C4a — Every enum is closed.** A complete `match` over another package's
  enum is accepted; a new variant is a breaking change of that package, which
  its ledger diff narrates (the contract-change codes `NK24xx`), and its users
  get `NK1151` when they update. An `else` over an enum is never warned about.
* **C4b — A package marks an exported enum open** (a word on the
  declaration); a `match` over an open enum outside its package needs an
  `else`, and a closed one is as C4a.
* **C4c — Every exported enum is open outside its package.** Every `match` over
  another package's enum needs an `else`.
* **C4d — As C4a, and an `else` over one's own enum is a warning** (OCaml's
  fragile match), so that a new variant is never silent inside a package.
* **C4e — As C4a, and an `else` is a warning where it stands for one case
  only, or for none.** An `else` that takes exactly one case (one variant, one
  value of `bool` or of a small integer type, one pattern as `NK1151` would
  name it) is a warning that names the case to write instead; an `else` no
  value reaches is a warning too. An `else` that takes several cases is the
  plain way to say "the rest" and is never warned about.

```nika
match s {
	Shape::Leaf(n) => n,
	else => 0,          // warning: takes only `Shape::Tagged(_)`; write that
}
match op {
	Op::Plus => a + b,
	else => 0,          // no warning: takes Times, Minus and Divide
}
```

| | D1 | D2 | D3 | D4 | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **C4a** | The library that adds a variant pays a major version; its users pay a compile error on update, which shows each place. | The ledger already compares a package's contract across versions. | None. | One rule for every enum. | A library that grows often forces its users to update in step. |
| **C4b** | The library pays a word where it means to grow; users pay an `else` only there. | The checker reads one word. | None. | Two kinds of enum, chosen by their author. | A word set wrongly is a contract change to undo. |
| **C4c** | Every user of every library pays an `else`, and loses the new-variant warning everywhere across packages. | None. | None. | Simple, and gives up what `NK1151` is for at the package boundary. | Silent misses across every package. |
| **C4d** | Every `else` written for brevity over a small enum pays a warning. | As C4a. | None. | Strong, and contradicts `else` as the plain way to say "the rest" (ADR-patterns-v1 D16). | Noise in ordinary code. |
| **C4e** | Only the `else` that hides a single case, or none, pays: it costs one arm to write the case out. The `match` that handles a few cases of a large enum and the rest alike pays nothing. | The compiler names the case to write; the coverage judgement already knows what reaches the `else`. | None. | A new variant is reported wherever a `match` names its cases, as with C4a, and the defensive `else` that would silently take it is the one warned about. | A warning where an `else` is meant to take a future variant; it is answered by writing the case out. |

**Recommended: C4a.** **Decided: C4e** (owner, December 6, 2026). A new case
is reported by the compiler anyway wherever a `match` names its cases, so a
defensive `else` adds no safety, and it can be wrong after a change: the case
it was written for is joined by one it was not. An `else` that stands for one
case is that risk with no saving, and one that stands for none is dead code.
An `else` that takes many cases, where a `match` handles a few of a large enum
and the rest alike, is not forced into arms: that would be far more ceremony
than the risk is worth. Whether a package may declare an exported enum open
(C4b) is a question for the package and ledger records (section 6), which can
be added to C4e without changing a program that has no open enum.

### C5 — What `NK1151` says, and a limit on the check

```text
error[NK1151]: This `match` doesn't handle `Shape::Tagged(Kind::Large)`.
```

* **C5a — One missing value**, the first in declaration order.
* **C5b — Up to three missing values**, and "and N others" past three; a part
  any value would do for is written `_`; a struct as `Point { x: 0, .. }`; a
  tuple of two subjects as a tuple.
* **C5c — Every missing value.**

And for a `match` whose matrix grows past what the checker can judge in
reasonable time (the algorithm's worst case is exponential in depth):

* **C5d — No limit.**
* **C5e — A limit**: past a budget of steps fixed by measurement, `NK1151`
  says the `match` is too large to judge and asks for an `else`; nothing is
  accepted without judgement.

| | D1 | D2 | D3 | D4 | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **C5a** | A `match` missing several values is fixed one compile at a time. | | | | |
| **C5b** | Nobody. | The compiler shows enough to see the pattern of what is missing. | | Rust's form. | |
| **C5c** | A large enum floods the message. | | | | |
| **C5d** | A pathological `match` hangs the build. | | | | |
| **C5e** | Only the pathological `match` pays an `else`. | | A budget check per step. | | A budget set too low refuses a real program; it is a number, raised by measurement. |

**Recommended: C5b with C5e.** Decided: C5b, and C5d for now: no budget
until a real program needs one, which is then measured and decided.

## 4. Decision

Decided by the owner: option C, with C1b, C2a, C3b, C5b and, for now, C5d
(December 5, 2026), and C4e (December 6, 2026).

### D1 — A `match` is complete when every value of the subject's type reaches an arm without a guard.

The checker judges this over every level of every arm's pattern. `else` and a
bare name cover everything.

### D2 — What a pattern covers.

* A name, `_` and `..` cover everything at their place.
* A variant covers the values of that variant whose parts its parts cover; a
  tuple and a struct likewise, part by part, a field left out by `..` covered
  whole.
* An `|` covers what any of its alternatives covers.
* `null` covers the absent value of a `T?`, and a pattern of `T` the present
  ones.
* `true` and `false` cover a `bool` together.
* Integer and character literals and ranges cover their values, and together
  complete the type where they span all of it (`0..=255` over a `u8`). (C1b)
* Text and floating-point literals cover themselves; only a name, `_` or
  `else` completes those types.
* A list pattern (ADR-patterns-v1 D46) covers the lengths it takes: `[]` the empty
  list, `[x, ..rest]` every list of one item or more.

### D3 — A guarded arm covers nothing. (C2a)

As ADR-patterns-v1 D19. Where a missing value is one a guarded arm would have taken,
`NK1151`'s note says that a guard covers nothing and that a range pattern does.

### D4 — A boxed part is a part like any other.

An arm that looks into a part the compiler boxed (ADR-246) covers what its
pattern covers there, as it would without the box. This replaces ADR-246 D5
item 1's "Such an arm covers no variant on its own for `NK1151`" and item 4's
rule for the alternatives of an `|`.

### D5 — An arm no value reaches is a warning, `NK1387`. (C3b)

The warning names the arm and the arm above it that takes its values. An
`else` after arms that take every value is such an arm (C4e): the warning
says the arms above take every value. The `else` is still not lowered. The
warning is staged: the compiler's own sources pass it before it is on for
every program.

### D6 — Every enum is closed, and an `else` that takes one case is a warning, `NK1388`. (C4e)

A `match` over an enum of another package is judged as one over one's own; a
variant a package adds is met by its users as `NK1151` wherever a `match`
names its cases. An `else` that takes exactly one case, one pattern as D7
writes it (`Shape::Tagged(_)`, `false`, `255` over a `u8`), is the warning
`NK1388`, whose help writes that case as the arm. An `else` that takes several
cases is never warned about. `NK1388` is staged as `NK1387` is.

### D7 — `NK1151` names up to three values that reach no arm, written as patterns. (C5b)

"This `match` doesn't handle `Shape::Tagged(Kind::Large)`." Past three, "and N
others". A part any value would do for is written `_`; a struct with the fields
that matter and `..`. The help stays: an arm for it, or `else`.

### D8 — The check has no budget. (C5d, for now)

The check runs to its answer. A budget (C5e) is decided when a real program
needs one, with the measurement that shows it.

### D9 — The lowering writes the catch-all `rustc` needs.

Where a `match` is complete by D1 but an arm was lowered as a guard (an arm
that looks into a boxed part, ADR-246 D5), the lowering ends the Rust `match`
with an arm that is never taken (`_ => unreachable!(…)`), so that `rustc`'s
own, narrower check agrees. Where no arm was lowered as a guard, none is
written, and `rustc`'s check stays the second line it is today.

## 5. Consequences

* A `match` with nested patterns needs no `else` when its arms take every
  value, and a new variant shows every `match` that misses it, at every level
  and across packages.
* A nested `match` that misses a value is `NK1151` with the value, not an
  internal compiler error.
* An arm in the wrong order, shadowed by one above it, is reported.
* The checker needs the part types of each variant and the interval of each
  integer type where it walks the patterns; it has both for typing patterns
  already. The algorithm is the one OCaml and Rust use.
* A package that adds a variant to an exported enum breaks its users'
  `match`es that name their cases, and only those: an `else` over several
  cases takes the new one.
* An `else` that stands for one case or for none is reported, so a defensive
  `else` does not silently take a new case.
* Part I 3.4 and 4.4, ADR-patterns-v1 D19 and ADR-246 D5 are rewritten to say it; the
  `NK1151` row in Part III names values instead of variants; `NK1387` is added
  for D5 and `NK1388` for D6.

## 6. What this does not decide

* **Whether a package may declare an exported enum open** (C4b), and whether
  the ledger diff narrates a new variant as a contract change: the package and
  ledger records.
* **A budget for the check** (C5e): decided when a program needs one.
* **A range the type cannot hold** (C1c): the range rules of ADR-patterns-v1 D28 to D30.
* **Patterns more than one level into a boxed part** (ADR-246 D4, `NK1193`):
  this record judges what the language accepts; it does not widen what the
  lowering writes.
* **A `match` over the error types that can arrive** (ADR-357): unchanged.
