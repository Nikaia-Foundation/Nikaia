# ADR-recursive-drop-v1: The memory of a value that reaches itself is freed at once; only what is left is walked, in a loop

**Status:** Accepted
**Date:** 2026-12-23
**Answers:** Does dropping, cloning or comparing a long value of a recursive
type overflow the stack, and who prevents it? (Dropping, cloning or comparing a
long list of a recursive type overflows the stack, #4595)
**Supersedes / Related:**
[ADR-327](adr-327.md) D16: the box of a recursive type stays one pointer wide;
this record decides how that box is taken down. D17 and D18: where a
value is placed and when it goes without its drop.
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

### Option D — free at once, walk only what is left

A value whose memory goes with its loop turn or its task is not walked at all
(ADR-327 D18 already says so for a turn). A loop is written only for the value
that has to be freed piece by piece, and only where it costs no more than the
recursion.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | only types that reach themselves get the loop | the developer writes nothing | a type that does not reach itself is lowered as before | drop, clone, `==`, hash all bounded the same way | the generated walk is replaced; no program text changes |
| **B** | every call of the glue pays the check | nothing written, but the program still stops | a check on every drop | a crash turned into another stop | programs that relied on the panic would change |
| **D** | only the value that is freed piece by piece is walked | the compiler places it | the common value gets cheaper: its walk goes | one rule with ADR-327 D17 and D18 | a value not proven keeps its walk, as today |
| **C** | the developer of every list pays | the developer writes the loop | none at run time | Nikaia's own `std` would need the loops by hand | none, but the crash stays |

## 4. Decision

Option D (owner, 2026-12-23). A was decided first, on the same day, and is
replaced: it puts a cost on every recursive type (a work list counted 4 to 10 %
more instructions on trees) for a crash only very long values reach. B lost because it keeps the stop and puts a cost on every drop; C
because it gives the compiler's defect to the developer.

### D1 — Memory is freed at once where it can be; a loop is only for what is left

In this order:

1. **No walk.** A memory-only value built whole in its turn is not dropped,
   whether it is lent straight to a call or bound to a name first (ADR-327
   D18). The same holds for a value built whole in its task's block that dies
   where the task ends: the block's end is its drop.
2. **Placed so that 1 applies.** A list built by a loop
   (`head = Cell { value: i, next: head }`) is built where `head` ends, in the
   turn or the block, because each assigned value holds the one before it and
   nothing is left behind. An assignment that drops the old value, or a list
   taken apart while the program goes on, stays placed as before: a value that
   dies early is never held longer than today.
3. **A loop for the rest.** A value that has to be freed piece by piece, of a
   type with exactly one field that reaches the type itself, is freed in a
   loop. The loop belongs to a generated wrapper around that field's box, not
   to the type, so the type can still be taken apart; it needs no unsafe code
   and nothing new in the runtime. It is built only if counting shows no
   measurable cost against the recursion.

There is no work list for a type with several fields that reach it. Its drop
stays recursive, so a very deep, one-sided tree that 1 and 2 do not cover can
still overflow the stack; that is left open (#4774).

### D2 — Clone, comparison and hash

These have to visit the value, so 1 and 2 of D1 do not help them. For a type
with exactly one field that reaches it they may run in a loop on the wrapper
of D1, under the same condition: no measurable cost. Their results are the
ones the recursive glue gives.

### D3 — Types that do not reach themselves are lowered as before

A type none of whose fields reaches it keeps the derived glue.

## 5. Consequences

Most recursive values get cheaper instead of dearer. Counted with callgrind on
40 turns that build a tree of depth 14 and sum it: 251 million instructions
with the walk, 89 million without it.

A long list no longer overflows when it is dropped: it is not walked, or it is
walked in a loop, if that loop passes D1's count. No lowered type carries a
hand-written `impl Drop` for this. A one-sided tree of great depth outside a
region keeps today's limit.

## 6. What this does not decide

A user's own recursion over such a value (a recursive `fn length`) is the
program's: whether it ends is the question of
[ADR-termination-v1](adr-termination-v1.md), and which of it runs as a loop is
decided by [ADR-tail-calls-v1](adr-tail-calls-v1.md).
