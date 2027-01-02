# ADR-checked-sum-blocks-v1: A long list of `i64` is summed in blocks, and every overflow is still noticed where it happens

**Status:** Accepted
**Date:** 2026-12-26
**Answers:** May a sum over any `i64` be added several elements at once, though
each addition is checked? (A sum over any `i64` notices an overflow, but costs
almost three times Rust's, #5310)
**Supersedes / Related:**
[ADR-prover-checks-v2](adr-prover-checks-v2.md): a check that is not proved is
never dropped. That holds here: the check is made for a block at a time.
[ADR-371](adr-371.md) D2: an instruction of one architecture is a safe function
of its module.
[ADR-367](adr-367.md) D4: a copy without the check below a length, for elements
whose type or range bounds the sum. Where that applies, it goes first.

## 1. Question

```nika
fn total(of: ref Vec[i64]) -> i64 {
    let mut all: i64 = 0
    for v in of {
        all += v
    }
    return all
}
```

Whether `all` leaves its type depends on the values, so no proof can drop the
check. A check on every addition also keeps the backend from adding several
elements at once: the loop takes 5.0 instructions an element, Rust without
checks 1.75. May the check be made for many elements together?

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | A release build does not check unless asked; with the check on, the loop adds one element at a time | A wrong sum goes unnoticed, or 5.0 instructions an element | counted, 2026-12-26 |
| Swift | Checks every addition in every build; `&+` wraps | One element at a time | from memory, not checked |

## 3. Options, weighed

Instructions of the whole call for n elements; hand-written Rust, `opt-level =
3`, x86-64 with SSE2 only, callgrind, 2026-12-26:

| n | 0 | 1 | 10 | 31 | 100 | 1000 | 100000 |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| each addition checked | 4 | 12 | 57 | 162 | 507 | 5007 | 500007 |
| Rust, no check | 4 | 16 | 46 | 85 | 197 | 1772 | 175022 |
| A, both signs | 23 | 39 | 68 | 128 | 310 | 2456 | 231362 |
| A, no negative number | 23 | 39 | 68 | 128 | 310 | 2066 | 181049 |
| B, 128 bits | 6 | 36 | 91 | 217 | 580 | 5405 | 537530 |

The rows of A take blocks of 256 only; what is left over is added one by one,
checked, with the failure in a function of its own (2.75 an element).

* **Option A: blocks.** A block is added without checks while its elements are
  tested for being small. Only a block with a large element is added one by one.
* **Option B: only the end result has to fit**, summed in 128 bits. No faster
  than the check, and a program that ends today would go on.
* **Option C: nothing.** 5.0 instructions an element.

## 4. Decision

**Option A.**

### D1 — A block is added without checks only where no partial sum can leave the type.

A block is at most 256 elements. It is taken where the sum before it lies in
-2^62 ..< 2^62 and each of its elements in -2^53 ..< 2^53. Every partial sum
then stays within 2^62 + 256 * 2^53 = 2^62 + 2^61, below 2^63. A block without
negative numbers may be tested against 0 ..< 2^54 instead, which is cheaper:
2^62 + 256 * 2^54 = 2^63, and the sum stays below it, since both bounds are
exclusive.

### D2 — Any other block is added by the program's own loop.

It starts from the sum before the block and checks each addition. So an overflow
ends the task at the same element, with the same message and line, as if every
addition had been checked. Nothing of the program can see which way was taken.

### D3 — A short list keeps the plain loop.

One comparison of the length decides it. The blocks are used from the length at
which they are cheaper, taken from a count.

Counted on 2026-12-28 with what Nikaia generates: **48 elements**, where the
call takes 188 instructions without negative numbers and 211 with both signs,
against 247. A shorter list pays 2 instructions
([the counts](../../../crates/unsafe/sum-blocks/README.md#what-it-costs)).

### D4 — It holds for a loop that only adds the elements of a list.

The body is `sum += element` and nothing else, the elements are `i64` lying side
by side, and the sum is a local `i64` that is not read in the loop. Where the
check is proved away, or ADR-367 D4 gives a copy without it, there is nothing
left to do here.

### D5 — The block's sum is a platform primitive.

It is a safe function written with the architecture's vector instructions. It
gets the elements and the sum before them, adds blocks as long as D1 holds,
and hands back the sum and how many elements it added. It never panics
and decides nothing else; the loop around it, D2 and D3 are the compiler's. On
an architecture without such a function the plain loop stays.

## 5. Reasons

* **The check stays exact.** The test for small elements is made on every
  element, and D1's bound is arithmetic, not a guess.
* **Written out, not left to the backend.** The same blocks as plain Rust take
  2.73 instructions an element: LLVM does not turn them into vector
  instructions well.
* **A block that fails costs about 7.3 an element** (computed: 2.3 for the
  attempt, 5.0 for the loop). Elements beyond 2^53 are rare in sums.

## 6. Consequences

* 2.3 instructions an element instead of 5.0, 1.8 without negative numbers.
* With both signs the sum stays about a third behind Rust without checks.
* A short list pays about two instructions for the comparison.
* The runtime gets a small piece of Rust, which the owner allowed on 2026-12-26.

## 7. What this does not decide

* Sums of other types, products, and loops that do more than add.
* Wider instructions than the architecture's base level offers.
