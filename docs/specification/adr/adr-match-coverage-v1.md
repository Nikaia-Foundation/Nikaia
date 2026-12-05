# ADR-match-coverage-v1: A `match` Is Complete When Every Value Reaches an Arm, Looked at Through Every Level of Its Patterns

**Status:** Open
**Date:** December 5, 2026
**Answers:** whether `NK1151` judges a `match` by the variants its arms name at
the top, or by the values its nested patterns take, boxed parts included
(#3280)
**Supersedes / Related:**
[ADR-291](adr-291.md) D19 (a `match` covers every case, `NK1151`; a guarded arm
covers nothing): this record would restate what "every case" is.
[ADR-246](adr-246.md) D5 items 1 and 4 (an arm that looks into a boxed part
covers no variant on its own): this record would replace that sentence.
[ADR-357](adr-357.md) D1, D5 (a `match` over the error types that can arrive):
unchanged.
[ADR-258](adr-258.md) (the four weights the options are weighed by).

## 1. Question

Does a `match` count as complete when every **variant** is named at the top of
some unguarded arm, as `NK1151` asks today, or when every **value** of the
subject's type reaches an unguarded arm, judged through every level of the
arms' patterns, the parts of a boxed part included?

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
| OCaml | Judges every level of every pattern; a `match` that misses a value is warning 8 with an example of the value ("Here is an example of a case that is not matched: `Tagged Large`"); an arm no value reaches is warning 11. Guarded arms cover nothing. | An algorithm over the pattern matrix (Maranget, *Warnings for pattern matching*, JFP 2007); exponential in the worst case, linear on real programs. | from memory, not checked against a current release |
| Rust | Judges every level; a non-exhaustive `match` is an error (E0004) naming up to three missing values as patterns; an unreachable arm is the `unreachable_patterns` warning. Integer ranges count: `0..=255` covers `u8`. Guarded arms cover nothing. A pattern cannot look through a `Box` on stable. | The same algorithm ("usefulness"); the same cost profile. | from memory, not checked against a current release |
| Haskell (GHC) | Judges every level; incomplete patterns are a warning (`-Wincomplete-patterns`, on with `-Wall`), and a missed value raises at run time. Guards are reasoned about only in simple cases. | Lower Your Guards (Graf et al., ICFP 2020) for guards and laziness. | from memory, not checked |
| Swift | Judges every level of enum payloads and tuples; non-exhaustive `switch` is an error. | Space-based algorithm. | from memory, not checked |

What does not transfer: Haskell's laziness and run-time failure (a Nikaia
`match` has no run-time miss). What transfers whole: the matrix algorithm, the
guarded arm that covers nothing, and the missing value written as a pattern.
Rust's own check cannot be borrowed, because it does not see through the box
the compiler writes (ADR-246): an arm that looks into one is lowered as a
guard, which `rustc` takes as covering nothing.

## 3. Options, weighed

### Option A — Keep the variant rule

`NK1151` names variants at the top; nested patterns are left to `rustc`, and an
arm that looks into a boxed part covers nothing. The program writes `else`
wherever a pattern nests.

```nika
match e {
	Expr::Num(n) => n,
	Expr::Add(Expr::Num(n), _) => n,
	else => -1, // needed today, and stays needed
}
```

### Option B — Count a box arm when its inner pattern takes everything

An arm that looks into a boxed part covers its variant when what it writes
there is irrefutable (`Expr::Add(Expr::Neg(x), _)` is not, so nothing changes
for it). Nested patterns outside boxes stay with `rustc`.

```nika
match e {
	Expr::Num(n) => n,
	Expr::Add(a, b) => …, // as today
}
```

### Option C — Judge every value, through every level

The checker runs the matrix algorithm over the arms' patterns, the parts of a
boxed part being parts like any other; the missing value is named as a
pattern.

```nika
match e {
	Expr::Num(n) => n,
	Expr::Add(Expr::Num(n), _) => n,
	Expr::Add(Expr::Add(_, _), _) => -1, // complete, no `else`
}
// with the last arm left out:
// error[NK1151]: This `match` doesn't handle `Expr::Add(Expr::Add(_, _), _)`.
```

### Option D — Leave coverage to `rustc` and translate its error

The lowering writes no catch-all of its own, and `rustc`'s E0004 is reported
as `NK1151` with its example.

```nika
// as option C for a program without boxed parts; with them, as option A
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | The common case pays: every nested `match` carries an `else`, and adding a variant is silent there. | The developer works: writes the `else`, and finds the missed case by testing. | No run-time cost. | Two rules for one question: the top level is this compiler's, the levels below are `rustc`'s, answered as an internal compiler error. | Already wrong today: the first example is an internal error a program can reach. |
| **B** | Pays only where the inner pattern is irrefutable, which the examples above are not. | Half: the `else` stays for every refutable inner pattern. | None at run time. | A third rule beside the two of A. | Cheap to undo; nobody would notice it was there. |
| **C** | Nobody pays: a complete `match` is accepted as written, an incomplete one names its missing value. | The compiler works: one algorithm in the checker. | No run-time cost; the lowering adds a catch-all `rustc` needs where an arm was lowered as a guard, which is never taken. Compile time grows with the arms times the pattern depth on real programs. | One rule at every level, with or without a box; the same as the guarded arm rule of D19. | A `match` wrongly judged complete is caught by `rustc` below it (the catch-all of D5 is written only where a box arm was lowered as a guard); one wrongly judged incomplete costs an `else`. Undoing it means going back to A. |
| **D** | As A wherever a pattern looks into a box, the case it is most needed for. | As C without boxes, as A with them. | None. | The rule a program meets depends on whether a type holds itself, which the program does not write. | The message is in `rustc`'s terms, translated. |

C is the only option under which the two examples of section 1 behave as the
program says. The weight that decides is D4: one rule for every level, whether
or not the compiler put a box there, as Part I 4.4 promises that a type which
holds itself is "built, read, matched and assigned as the type it declares".

## 4. Decision

*Proposed; nothing is decided until the owner accepts it.* Option C.

### D1 — A `match` is complete when every value of the subject's type reaches an arm without a guard.

The checker judges this over every level of every arm's pattern. A **guarded
arm covers nothing** (ADR-291 D19, unchanged). `else` and a bare name cover
everything.

### D2 — What a pattern covers.

* A name, `_` and `..` cover everything at their place.
* A variant covers the values of that variant whose parts its parts cover; a
  tuple and a struct likewise, part by part, a field left out by `..` covered
  whole.
* An `|` covers what any of its alternatives covers.
* `null` covers the absent value of a `T?`, and a pattern of `T` the present
  ones.
* `true` and `false` cover a `bool` together.
* An integer literal or range covers its values; literals and ranges together
  cover the type where they span all of it (`0..255` over a `u8`).
* A text, a floating-point number and a character are covered only by a name,
  `_` or `else`: their literals cover themselves.
* A list pattern (ADR-355 D5) covers the lengths it takes: `[]` the empty
  list, `[x, ..rest]` every list of one item or more.

### D3 — A boxed part is a part like any other.

An arm that looks into a part the compiler boxed (ADR-246) covers what its
pattern covers there, as it would without the box. This replaces ADR-246 D5
item 1's "Such an arm covers no variant on its own for `NK1151`" and item 4's
rule for the alternatives of an `|`.

### D4 — `NK1151` names a value that reaches no arm, written as a pattern.

"This `match` doesn't handle `Shape::Tagged(Kind::Large)`." Up to three such
values are named, and "and others" where there are more; a part any value would
do for is written `_`. The help stays: an arm for it, or `else`.

### D5 — The lowering writes the catch-all `rustc` needs.

Where a `match` is complete by D1 but an arm was lowered as a guard (an arm
that looks into a boxed part, ADR-246 D5), the lowering ends the Rust `match`
with an arm that is never taken (`_ => unreachable!(…)`), so that `rustc`'s
own, narrower check agrees. Where no arm was lowered as a guard, none is
written, and `rustc`'s check stays the second line it is today.

## 5. Consequences

* A `match` with nested patterns needs no `else` when its arms take every
  value, and adding a variant to a type shows every `match` that misses it, at
  every level.
* A nested `match` that misses a value is `NK1151` with the value, not an
  internal compiler error.
* An `else` that becomes unreachable is still accepted, as an `else` after
  arms naming every variant is today (it is not lowered).
* The checker needs the part types of each variant where it walks the
  patterns; it has them for typing the patterns already. The algorithm is the
  one OCaml and Rust use; its worst case is exponential in pattern depth, its
  cost on real programs linear in the arms.
* Part I 3.4 and 4.4, ADR-291 D19 and ADR-246 D5 would be rewritten to say it;
  the `NK1151` row in Part III names a value instead of a variant.

## 6. What this does not decide

* **An arm no value reaches** (OCaml's warning 11, Rust's
  `unreachable_patterns`): the same algorithm finds it. Whether it is a warning
  of its own, and what our own code must first pass, is a separate question.
* **Patterns more than one level into a boxed part** (ADR-246 D4, `NK1193`):
  this record judges what the language accepts; it does not widen what the
  lowering writes.
* **Guards the compiler could reason about** (`if n > 0` beside `if n <= 0`):
  a guarded arm still covers nothing.
* **A `match` over the error types that can arrive** (ADR-357): unchanged.
