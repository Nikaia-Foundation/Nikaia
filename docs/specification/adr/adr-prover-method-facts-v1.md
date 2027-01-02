# ADR-prover-method-facts-v1: A Method That Is One Expression Is Its Expression, Fields Included

**Status:** Accepted
**Date:** December 20, 2026
**Answers:** how `(buffer.len() - size) * 1000` in `examples/http` is proved
when the loop guard reads `buffer.len()` and the body reads it again (#1828),
without trusting a property nobody checks
**Related:** [ADR-prover-stated-facts-v1](adr-prover-stated-facts-v1.md) D3 (an
expression function publishes `result == e`), §4 option D (a body read across
a package is a contract nobody wrote); [ADR-prover-walk-v1](adr-prover-walk-v1.md)
D11, D13 (a length is one name per path, an `i64` below 2^60 where the elements
take space); [ADR-contracts-v1](adr-contracts-v1.md) D10 (what crosses a package), D19 (a breaking
change of a contract is warned); [ADR-platform-layer-v1](adr-platform-layer-v1.md)
(what stays Rust); [ADR-touch-kinds-v2](adr-touch-kinds-v2.md) D5 (a touch set
says what a call can conflict with, not whether it is deterministic)

## 1. Question

`while buffer.len() < end { let due = (buffer.len() - size) * 1000 ... }`:
the walk gives each call a fresh name (`result#14`, `result#17`), so the guard
says nothing of the body's reading and the multiplication stays checked.
When may two calls of a method be one value?

## 2. What was ruled out, and why

A rule from the signature (`ref self`, no `mut` argument, `touches = []`, a
receiver whose type passes ADR-mutability-v1 D2's depth rule) was proposed and refused
(owner, 2026-12-20). It names the ways a call can differ, and so misses the
ones nobody named: a method that starts two tasks on a channel it makes itself
and returns who came first, a race on a `SharedMut` or a `try_lock` of its
own, a counter task that stands in for a clock. None reaches `self`, none is
a touch (ADR-touch-kinds-v2 D5 answers what a call can conflict with, not
whether it is deterministic), and `sync` does not exclude them (ADR-005's
blocking compute scope runs `sync` children in parallel). A list of what
makes a call nondeterministic is never known to be complete.

A property "deterministic" inferred from bodies, a whitelist like `sync`
(ADR-288), would be sound up to the platform functions declared by hand; it
is a decision of its own and not taken here (§6).

## 3. Decision

### D1 - The rule is built only from what the prover reads.

Two readings are one value only where the walk can see why: a length is one
name per path until the path changes (ADR-prover-walk-v1 D11, D13), and an
expression function is its expression (ADR-prover-stated-facts-v1 D3).
Nothing is assumed of a call from its signature or its touch set.

### D2 - D3 of ADR-prover-stated-facts-v1 holds for a method, and its expression may read `self`'s fields.

A `sync` method whose body is a single `return e`, where `e` reads its
parameters, `self` and `self`'s fields (paths such as `self.bytes`, and a
length of one, `self.bytes.len()`), publishes `ensures result == e`. At a call
`r.m(a)` the walk takes `e` with `r` for `self` and `a` for the parameters, so
`buffer.len()` is the length named by the path `buffer.bytes`, the same name
at every reading. As in D3, it is a contract like any other: ADR-contracts-v1 D15 warns
when it changes in the breaking direction, and it crosses a package because
it is published, not observed. A private field in `e` is a path the walk
names; the caller cannot write it, and needs not to.

### D3 - A change of the receiver forgets it.

A call taking `ref mut self` on `r`, or any write to `r` or a part of it,
forgets every fact on the paths under `r`, as a push forgets a list's length
today (`bounding_forget_parts`). `buffer.take(more)` therefore makes the next
`buffer.len()` a new reading; between the guard and the body nothing changes
`buffer`, so both readings are one.

### D4 - `http1::Buffer` and `http1::Head` are written in Nikaia.

Its body is Rust today (`crates/nikaia-std/src/http1.rs`), which the prover
cannot read, and only a hand-written `ensures` speaks for it. It moves to
`std` in Nikaia with `len` as `return self.bytes.len()` (and
`is_empty`, `head_end`, `head`, `text_from`, `text_between`, `take`,
`discard` beside it), and `Head` with `length` as `return self.length` (the
guard's `asked.length() <= body_cap` and the body's `end = size +
asked.length()` are two readings of one field, `result#3` and `result#6` in
the builder's `--bounds-trace 437` of 2026-12-20); what cannot be said in Nikaia stays a platform call
under ADR-platform-layer-v1. No `ensures` relating `result` to `self` is
written by hand in `std.contracts`: the body states it.

### D5 - The criterion.

With `assert(body_cap <= 1099511627776)` at the top of `request` (and the
same in `answer` and `listen`, whose calls must prove it; decided on #1828
on 2026-12-13), `cd examples/http && nikaia check --bounds src/main.nika`
reports `size + asked.length()` (main.nika:412) and
`(buffer.len() - size) * 1000` (main.nika:430) proved, and a test in
`tests/compiler/tests/` shows a method of one expression over a field giving
one value at two readings, and a new value after a `ref mut self` call
between them.

## 4. Consequences

* A wrapper of a `std` container proves what the container proves, without a
  word from its author beyond writing the method as one expression.
* The only trust added is the one the walk already places in a container's
  length.
* A method whose body is more than one expression gives a fresh value per
  call, as today.

## 5. Decided by

The owner, 2026-12-20, on #1828, after the signature rule of §2 was refused
(`docs/supervisor.md`, *Language decisions*: not obvious, so the owner's).
`Head` in D4 follows from D5 under the same rule: the criterion is not
reachable without it.

## 6. What this does not decide

* An inferred property "deterministic" for bodies of more than one
  expression (§2): its whitelist, the platform functions it trusts, and how it
  is promised across a package.
* `due - body_started.elapsed().in_millis()` (main.nika:434): a clock reading
  is never one value at two calls, whatever this ADR says.
