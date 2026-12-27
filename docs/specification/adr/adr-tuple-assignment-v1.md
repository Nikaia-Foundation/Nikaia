# ADR-tuple-assignment-v1: `(a, b) = v` Assigns Each Part to the Place at Its Position; the Right Side Is Evaluated First, Then the Places From Left to Right

**Status:** Accepted
**Date:** December 27, 2026
**Answers:** #5642: whether a tuple on the left of `=` is part of the language
**Related:**
[ADR-356](adr-356.md) (the nested tuple pattern of `let` and `for`);
[ADR-291](adr-291.md) D1-D6 (taking a tuple apart, `_`, `NK1136`);
[ADR-collections-v4](adr-collections-v4.md) D41 (a read has a place in its statement)

## 1. Question

**May a tuple stand on the left of `=`, and what does it mean there?**

`let (a, b) = pair()` binds two new names. No record said whether
`(a, b) = pair()` may assign two that exist. The parser took it by accident, and
the passes behind it did not know the form. The bounds prover did not see `i`
written in `(i, b) = pick(2)`, so a later `v[i]` read past the end of the list
without a check; two swapped lists were refused with a false `NK2105`;
`(a, 3) = pair()` ended in an internal compiler error.

## 2. How others do it

From memory, not checked.

| Language | Its answer | What it costs there |
| :--- | :--- | :--- |
| Rust | `(a, b) = pair();` since 1.59, with `_` and nesting; a compound assignment is refused | two forms, `let` and assignment, with the same shape |
| Python | `a, b = b, a`; the right side first, then the targets from left to right | a later target sees what an earlier one assigned: `i, xs[i] = 1, 2` |
| Swift | `(a, b) = (b, a)` | nothing beyond the form |
| Go | `a, b = b, a`; the indices on the left are evaluated before anything is assigned | a second rule for the order inside one statement |

What transfers: the form, the right side first, `_` and nesting.

## 3. Options, weighed

| Option | Why it lost / won |
| :--- | :--- |
| Refuse it at the target | a program writes `let t = pair()`, `a = t.0`, `b = t.1` for what `let` says in one line, and a reader who knows the `let` form expects the other |
| Allow it, all targets' indices evaluated before the first assignment (Go) | a target would mean something else in a tuple than on its own line |
| **Allow it, as the assignments one after another** (chosen) | one sentence explains it, and no pass behind the rewrite learns a new form |

Under [ADR-258](adr-258.md): who does not write it pays nothing, and who does
pays what the written-out assignments cost; the compiler writes the temporary
names, not the developer; and it adds no exception, since each position
follows the rules of an assignment that stands alone.

## 4. Decision

### D1 — `(a, b) = v` is `v` taken apart, then one assignment per position.

It means `let (t1, t2) = v`, then `a = t1`, then `b = t2`, where no program can
name `t1` and `t2`.

* The right side is evaluated whole before anything is assigned. So
  `(a, b) = (b, a)` swaps, for lists as for numbers.
* The places are assigned from left to right. An index or a call inside a place
  is evaluated when its turn comes: in `(i, xs[i]) = (1, 7)` the element at 1 is
  the one assigned.
* Every rule of an assignment holds at each position, with the message at that
  position: a name that is not `mut` is `NK1139`, a wrong type is that
  assignment's error, and an index is checked or proved as on its own line.

### D2 — A position is a place, `_`, or a tuple of these.

A place is what the left side of a single `=` may be: a name, a field, an
element. `_` drops its part. A nested tuple takes its part apart as deep as it
is written: `((a, _), p.x) = (pair(), 5)`. A tuple of another width than the
value's is refused as a `let`'s is (`NK1283`).

### D3 — Only `=` takes a tuple.

`(a, b) += (1, 2)` is refused with `NK1191`: a tuple has no arithmetic, on the
left of `+=` as elsewhere. The same holds for a name that is a tuple, `t += (1, 2)`.

### D4 — A target that is no place is refused with `NK1432`.

`3 = a`, `pair() = v` and the `3` in `(a, 3) = pair()` are refused there, and the
help names what may stand on the left: a name, a field, an element, `_` in a
tuple. Until now they ended in an internal compiler error (`NK1343`).

### D5 — The rewrite stands before the checker.

The checker, the prover, the views' and the lowering's passes see the plain
assignments of D1, each with the span of its own target. None of them handles a
tuple as a target.

## 5. Consequences

* One more form to learn, with the shape `let` already has.
* A place that reads what an earlier position assigned sees the new value. It is
  the order of the lines written out, and D1 says so.
* The unchecked read of #5642 and the false `NK2105` of #5613 go with the
  form that caused them.

## 6. What this does not decide

* A struct or a list pattern on the left of `=`.
* A tuple assignment as an expression: it stays a statement, as every
  assignment is.
* New names among the positions; a `let` binds them.
