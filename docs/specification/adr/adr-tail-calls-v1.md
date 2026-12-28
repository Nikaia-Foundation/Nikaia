# ADR-tail-calls-v1: A function that calls itself last, inside the value it returns, or adds to its own result, runs as a loop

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

The owned version of a function that rebuilds its tree
([ADR-views-v5](adr-views-v5.md) D36) is this loop too: a turn goes on with the
part it takes out of its box, and that box holds the turn's new cell. A list
rebuilt at its last use is walked without a call and without an allocation.

### D3: nothing may be left to do after the call

In each form the call stays an ordinary call where

* a value of this pass with its own `Drop` or `Cleanup` ends after it: that is
  work, and its order is visible;
* the call stands inside a returned value that holds, anywhere inside, one with
  its own `Drop` or `Cleanup`: freed after a failure, the part built would end
  in another order;
* it stands inside a `catch`, or in a block that does something when it ends;
* an argument lends a value this pass made, which would have to live on. A
  fallback behind a `??` whose left side is proved not `null` is never made and
  does not count, as in D2's example;
* the function stands under a settle point, or waits for its own tasks at its
  end: the cleanups and the waiting come after the call;
* it stands in a loop that settles each turn and hands on something made in that
  turn, other than a plain number: the turn's end would come before its use;
* a value of this pass is a `Seq` or a function value made by a call of the
  program's own, or has a type the compiler cannot tell: it may hold one with
  its own `Drop` or `Cleanup`, and nothing says that it does not.

A call that stays one runs on the stack that grows
([ADR-recursion-depth-v1](adr-recursion-depth-v1.md) D6).

Memory that a pass owns and does not lend is freed when the pass ends, which is
earlier than a call would free it.

### D4: it is a rule, not an optimisation

It holds in every build and is written in Part I 5.7. There is no annotation
and no message: a call outside the three forms is a call. A trace shows one
frame for all passes.

### D5: a self call whose result is added to, or multiplied, is a loop

*(Added 2026-12-25, owner, #5195.)* A function returns a whole number. Each path
that calls the function returns `e + f(…)` or `f(…) + e`, with one self call;
every other path returns a value without one. The calls use the same operator on
every path, `+` or `*`. A path that returns `f(…)` unchanged (D1) adds nothing.

```nika
fn length(of: ref Cell) -> i64 {
    let next = of.next ?? return 1
    return 1 + length(next)
}
```

**The loop carries what was added so far**, and each addition is checked as
every addition is. It adds from the front, the calls from the back, so one order
can pass the type's limit where the other does not:

* Where the loop's order overflows, the function starts again as the recursion
  it was, with the outermost call's arguments, and ends as that ends: with its
  result, or with the overflow at its place. A pass is run twice then.
* Where only the calls' order overflowed (`[-1, 1, 9223372036854775807]`), the
  program ended before and now has the right sum. No program ends that did not
  before, and no result differs.
* Where every addition is proved to stay inside the type, neither the check nor
  the recursion is written.

**A pass has no effect, since it may run twice.** It stays a call where the
function

* has a `mut` parameter, takes code, or owns a parameter that is no number: the
  first arguments have to be there for the second start;
* pauses, or calls a function that pauses, takes a lock or touches a resource
  (its `touches`, Part III 13.5) or that no contract describes;
* makes a value of any type, or calls anything, where a type's own `Drop`,
  `Cleanup`, `Eq`, `Ord`, `Hash` or `Iterator` in the program or its packages
  does one of these: no contract says which of them a callee runs;
* is a method that answers a trait, has a `comptime` parameter, or takes a
  `Shared` value: it is written more than once;
* is on a cycle with another function;
* calls itself anywhere else: twice in a path, in an argument, before the
  `return` (`let r = f(x)`), or in `1 + f(x) + 2`;
* writes something after the call that may fail, or is more than names, fields,
  literals and comparisons of these: the loop computes it before the call.

The recursion that runs after an overflow is as deep as the first one was, so it
raises the stack as [ADR-recursion-depth-v1](adr-recursion-depth-v1.md) D6 does.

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
* Two self calls in one constructor or one sum (a tree), a self call in a nested
  constructor, and a sum of floats, whose order changes the result.
  They are the question of "A recursion never ends the program: a loop, a proved
  depth, or a stack that goes on in memory" (#4786).
