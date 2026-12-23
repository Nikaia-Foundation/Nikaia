# ADR-recursive-drop-v1: The cleanup of a type that reaches itself walks without recursion

**Status:** Accepted
**Date:** 2026-12-23
**Answers:** Does dropping, cloning or comparing a long value of a recursive
type overflow the stack, and who prevents it? (Dropping, cloning or comparing a
long list of a recursive type overflows the stack, #4595)
**Supersedes / Related:**
[ADR-327](adr-327.md) D16: the box of a recursive type stays one pointer wide;
this record decides how that box is taken down.
[ADR-termination-v1](adr-termination-v1.md): asks whether a program's own
recursion ends; the compiler's generated walks are not the program's and are
not reported there.

## 1. Question

Which part makes the drop, clone, comparison and hash of a type that reaches
itself (`struct Node { value: i64, next: Node? }`) safe for any length: the
lowering, a check at run time, or nobody?

Today the lowering hands these to Rust's derived and generated glue, which
recurses once per link: a chain of 200 000 cells ends the program with a stack
overflow when it is dropped (exit 134), while 20 000 pass. The program wrote no
recursion; the crash is the compiler's. A list, a tree spine or a queue built in
a loop is ordinary Nikaia, so this cannot default to "the developer avoids it".

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | Drop glue recurses; a long `Box` list overflows; the author writes a loop in `impl Drop` by hand | every author of a linked structure pays | from memory, not checked (the "too many lists" text shows the hand-written loop) |
| Koka (Perceus) | Generated drop is iterative for the reused spine; freeing decrements in a loop | nothing for the developer | from memory, not checked |
| Lean 4 | Runtime frees with an explicit work stack | nothing for the developer | from memory, not checked |
| OCaml, Java, Go | A tracing collector frees without recursion; structural equality and deep copies still recurse and can overflow | collector; equality stays a trap | from memory, not checked |

What does not transfer: the collectors. Nikaia frees at the end of a value's
life, like Rust, so the walk is the compiler's to write.

## 3. Options, weighed

### Option A — the lowering writes the walk without recursion

```nika
struct Node { value: i64, next: Node? }   // nothing written by the developer
```

For a type whose fields reach the type itself, the lowering writes the drop
(then clone, `==`, hash) as a loop: with one field that reaches itself, the
loop follows that field and takes each cell apart before the next; with
several, a work list of boxes on the heap holds what is still to be done.

### Option B — a stack check at run time

The generated glue stays recursive; a guard grows the stack or turns the
overflow into a panic with a message.

### Option C — report only

`--stack` or a diagnostic names the types whose glue recurses; the developer
writes the loop.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | only types that reach themselves get the loop | the developer writes nothing | a type that does not reach itself is lowered as before | drop, clone, `==`, hash all bounded the same way | the generated walk is replaced; no program text changes |
| **B** | every call of the glue pays the check | nothing written, but the program still stops | a check on every drop | a crash turned into another stop | programs that relied on the panic would change |
| **C** | the developer of every list pays | the developer writes the loop | none at run time | Nikaia's own `std` would need the loops by hand | none, but the crash stays |

## 4. Decision

Option A. It is an internal choice of the lowering that removes a crash and
changes nothing else a program can observe, so it is decided by the
supervisor's rule for obvious language decisions (`docs/supervisor.md`,
*Language decisions*, owner 2026-10-31). B lost because it keeps the stop and
puts a cost on every drop; C because it gives the compiler's defect to the
developer.

### D1 — A type that reaches itself is taken down without recursion

When a type's fields reach the type itself (directly, through `T?`, a box or
an enum variant), the lowering writes its drop so that the stack depth does
not grow with the value: one field that reaches itself is followed in a loop,
several go to a work list on the heap. The order in which the parts are freed
is not observable and is not specified.

### D2 — Clone, comparison and hash follow the same rule

The clone, `==` and hash the lowering writes for such a type also run in
bounded stack depth, with a loop or a work list as in D1. Their results are
the ones the recursive glue gives.

### D3 — Types that do not reach themselves are lowered as before

A type none of whose fields reaches it keeps the derived glue; it pays nothing
for D1 and D2.

## 5. Consequences

A long chain, tree spine or queue of a recursive type can be dropped, cloned,
compared and hashed at any length the memory holds. The lowered Rust for such
a type carries a hand-written `impl Drop` (and, with D2, `Clone`, `PartialEq`,
`Hash`) instead of the derive; the emitter that writes it is Nikaia. The work
is #4595, the drop first.

## 6. What this does not decide

A user's own recursion over such a value (a recursive `fn length`) is the
program's and stays the question of [ADR-termination-v1](adr-termination-v1.md)
and of the stack size; it is not rewritten.
