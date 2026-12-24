# ADR-tail-calls-v1: A function that calls itself last, or inside the value it returns, runs as a loop

**Status:** Accepted
**Date:** 2026-12-23
**Answers:** Which calls of a function to itself use no stack, and may a program
rely on it? (A recursive call inside the returned constructor, and a plain
`return f(x)`, run in constant stack, #4761)
**Supersedes / Related:**
[ADR-recursive-drop-v1](adr-recursive-drop-v1.md): frees a recursive value
without a call per link; without it a long list built here still ends the
program when it dies.
[ADR-termination-v1](adr-termination-v1.md): asks whether a recursion ends. That
question stays; a loop that never ends is no better than a call that never does.
[ADR-327](adr-327.md) D16: the box of a recursive type, whose empty place the
second form fills.

## 1. Question

Does the language promise that a call of a function to itself takes no stack,
and for which forms?

Today every call is a call of the backend, one frame each. A `map` over a
recursive list, or a countdown by `return f(n - 1)`, ends the program with a
stack overflow at a depth set by its input. Without an answer a program cannot
rely on either form, and whoever writes one has to guess.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Scheme | Every call in tail position takes no stack, to any function; the standard demands it | A call convention made for it; the frames are missing in a trace | from memory, not checked |
| Scala | A self call in tail position is a loop; `@tailrec` makes a miss an error | An annotation to be sure | from memory, not checked |
| Koka | Also a call inside a returned constructor: a loop fills the hole of the last cell | One pass in the compiler | Leijen and Lorenzen, "Tail Recursion Modulo Context", POPL 2023, section 5 |
| OCaml | The same for constructors, on request with `[@tail_mod_cons]` | An annotation; two versions of the function | from memory, not checked |
| Rust | Promises nothing; the backend may do it | A program works in release and overflows in debug | from memory, not checked |

Scheme's rule for calls to *any* function does not transfer: the backend has no
such call. Koka fills the hole of a cell that others may count; here the cell
has one owner, so the hole is an ordinary place in the new value.

## 3. Options, weighed

### Option A: no promise

```nika
fn down(n: i64) -> i64 {
    let mut left = n
    while left != 0 { left -= 1 }   // written by hand
    return 0
}
```

### Option B: the constructor form only

```nika
return Cell { value: x.value + 1, next: up(x.next) }   // a loop
return down(n - 1)                                     // a frame per call
```

### Option C: both forms, promised

```nika
return Cell { value: x.value + 1, next: up(x.next) }   // a loop
return down(n - 1)                                     // a loop
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | Every recursion over input is limited | The developer writes the loop, and for a rebuilt list a hard one | Nothing | A list may be of any length, a function over it not | Nothing to undo |
| **B** | Only such functions change | One pass | Nothing | The simpler form is the one that fails | Extending it breaks nobody |
| **C** | Only such functions change | Two forms of one pass | Nothing | The last thing done takes no stack, in both forms | A promise is hard to take back: programs rely on it |

## 4. Decision

Option C (owner, 2026-12-23).

### D1: a self call that is the last thing done is a loop

A function or method that calls itself, with the same type arguments, and whose
own value is that call's value unchanged, goes back to its start with the new
arguments. This holds for `return f(x)`, for a last expression, for the arm of
a returned `match` or `if`, and for the last statement of a function without a
value. The arguments are all computed before the first of them is put in place.

```nika
fn down(n: i64) -> i64 {
    if n == 0 { return 0 }
    return down(n - 1)
}
```

### D2: a self call inside the returned constructor is a loop

Where a function returns a struct or an enum variant and one field of it, of
the function's own type, is a call to itself, the new value is built with that
field empty, and the loop goes on by filling it.

```nika
fn up(c: Cell?) -> Cell? {
    if c == null { return null }
    let x = c ?? Cell { value: 0, next: null }
    return Cell { value: x.value + 1, next: up(x.next) }
}
```

A field written after the call is computed before the loop goes on, so it is a
name, a field or a literal; anything else there could fail or act in another
order than written, and the call stays a call. So does a call before a field
that reads through a `mut` parameter, which a later pass may change. So does
one in an enum with no variant without fields: the field has no empty value.
Where a later pass fails, the error leaves the function and the part already
built is freed; nobody has seen it.

### D3: nothing may be left to do after the call

The call stays an ordinary call where

* a value of this pass with its own `Drop` or `Cleanup` ends after it: that is
  work, and its order is visible;
* the call stands inside a returned value that holds, anywhere inside, one with
  its own `Drop` or `Cleanup`: freed after a failure, the part built would end
  in another order;
* it stands inside a `catch`, or in a block that does something when it ends;
* an argument lends a value this pass made, which would have to live on. A
  fallback behind a `??` whose left side is proved not `null` is never made and
  does not count, as in D2's example.

Memory that a pass owns and does not lend is freed when the pass ends, which is
earlier than a call would free it.

### D4: it is a rule, not an optimisation

It holds in every build and is written in Part I 5.7. There is no annotation
and no message: a call outside the two forms is a call. A trace shows one frame
for all passes.

## 5. Consequences

* A self call with nothing left to do no longer overflows the stack; one that
  never ends now runs on instead of ending the program. `--terminates` reports
  it as before.
* A list rebuilt by recursion may be as long as memory allows, once
  [ADR-recursive-drop-v1](adr-recursive-drop-v1.md) is built.
* Adding a `Drop` to a value held across such a call turns the loop into calls.

## 6. What this does not decide

* A call to another function, functions that call each other, a function value,
  and a call through a trait value.
* Two self calls in one constructor (a tree), a self call in a nested
  constructor, and a recursion that calculates with the result (`1 + len(x)`).
  They are the question of "A recursion never ends the program: a loop, a proved
  depth, or a stack that goes on in memory" (#4786).
