# ADR-recursion-depth-v1: A Recursion Never Ends the Program: It Is a Loop, Its Depth Is Proved to Fit, or Its Stack Goes On in Memory

**Status:** Accepted
**Date:** 2026-12-23; D4 amended and D7 added 2026-12-25 (owner, #4794); D8 added
2026-12-26 (owner, #4796)
**Answers:** What does the compiler do about a recursion that may be deeper
than the stack? ("A recursion never ends the program: a loop, a proved depth,
or a stack that goes on in memory", #4786)
**Supersedes / Related:**
* [ADR-termination-v1](adr-termination-v1.md): asks whether a recursion ends
  and lists how deep it can stand (`--stack`). It leaves open what is done
  about a depth and how large a frame is; this record decides both.
* [ADR-tail-calls-v1](adr-tail-calls-v1.md) (Part I 5.7): a self call that is
  the last thing done, the one recursive field of a returned constructor, or
  whose result is added to or multiplied, is a loop. It is D1's first step.
* [ADR-recursive-drop-v1](adr-recursive-drop-v1.md): how a recursive value is
  freed without a call per link.
* [ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md) D4, D8, D11: facts
  found across a call, by induction over a recursion.
* [ADR-327](adr-327.md) D5, D6, D14: a task's memory budget, and what a full
  one does.

## 1. Question

A function called on data that is nested too deep overflows the stack, and the
operating system ends the whole program. The caller gets no error, a `catch`
sees nothing, and other tasks end with it. Who prevents that, and what does it
cost a recursion that is not deep?

It cannot default to "the developer avoids it": the depth often comes from
outside, and nothing in the program's text shows where the limit is. On the
machine measured it is 8 MiB for `main` and 2 MiB for a worker thread, so the
same function on the same value can pass in one and end the program in the
other.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Quantitative CompCert (C) | a bound on the stack in terms of the frame sizes, which the compiler supplies afterwards | automatic only without recursion and function pointers; a recursion's bound is proved by hand | [Carbonneaux and others, PLDI 2014](https://www.cs.yale.edu/homes/hoffmann/papers/veristack2014.pdf) |
| Liquid Haskell | a measure on a type, stated at each constructor, so a rebuilt value has it again | measures are written; the built-in one adds the children up, so it is a size, not a height | [its specification](https://raw.githubusercontent.com/ucsd-progsys/liquidhaskell/develop/docs/mkDocs/docs/specifications.md) |
| Koka | a call under a constructor becomes a loop; a tree whose nodes are dead is walked in its own nodes, with no stack | the nodes must have one owner at run time | [TRMC](https://www.microsoft.com/en-us/research/uploads/prod/2022/07/trmc.pdf), [FP²](https://www.microsoft.com/en-us/research/uploads/prod/2023/05/fbip.pdf) |
| Go | the stack grows by copying; each function compares the stack pointer first | the comparison in nearly every function; past 1 GB the program ends, with no way to recover | [stack.go](https://raw.githubusercontent.com/golang/go/master/src/runtime/stack.go), [proc.go](https://raw.githubusercontent.com/golang/go/master/src/runtime/proc.go) |
| GHC | the stack is made of blocks on the heap; past 80 % of the memory the thread gets an exception | its own calling convention | [user's guide](https://downloads.haskell.org/ghc/latest/docs/users_guide/runtime_control.html) |
| OCaml 5 | a stack of its own, 1 GiB by default, then the exception `Stack_overflow` | a check when a function starts | [manual](https://ocaml.org/manual/5.3/runtime.html), [config.h](https://raw.githubusercontent.com/ocaml/ocaml/trunk/runtime/caml/config.h) |
| Rust | none; it dropped growing stacks in 2013 and lets the system map pages as they are touched | an overflow ends the program | [the announcement](https://mail-archive.com/rust-dev@mozilla.org/msg06296.html) |
| Readers of nested data | a limit on the nesting: serde_json 128, .NET 64, PHP 512, Jackson 1000, simdjson 1024, Go 10000 | an error where the text is read; serde_json's own `Drop` needs care once the limit is lifted | [serde_json](https://raw.githubusercontent.com/serde-rs/json/master/src/de.rs), [Go](https://raw.githubusercontent.com/golang/go/master/src/encoding/json/scanner.go), [simdjson](https://raw.githubusercontent.com/simdjson/simdjson/master/doc/dom.md) |

What does not transfer: Go moves a stack by rewriting the pointers into it.
Rust code holds such pointers in places nobody lists, so a stack cannot be
moved here. GHC's and OCaml's stacks are their own; ours is the system's,
because foreign code runs on it.

## 3. Options, weighed

### Option A — a limit every recursive function throws at

```nika
fn sum(t: ref Tree) -> i64 throws {    // may fail: nested too deep
    return match t {
        Tree::Leaf => 0,
        Tree::Node(l, v, r) => sum(l) + v + sum(r),
    }
}
```

### Option B — a check in every recursive function that grows the stack

```nika
fn sum(t: ref Tree) -> i64 {           // nothing written, a check in each call
    return match t {
        Tree::Leaf => 0,
        Tree::Node(l, v, r) => sum(l) + v + sum(r),
    }
}
```

### Option C — the first step that holds: a loop, dead nodes, a proved depth, a stack in memory

The source is option B's; there is no check where a step before the last holds.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | everyone who sums a tree handles a failure that hardly ever comes | the developer writes `throws` up the calls | a counter in each call: 14.5 instructions a node against 10.25 | a failure for a thing the program did not do | every signature changes back |
| **B** | every recursion pays, however shallow | nothing written | 11.75 instructions a node against 10.25 | one rule | the check is taken out again |
| **C** | only a depth nobody can bound costs anything | nothing written | none where a step holds | the same order for every function | a function moves to a later step; no source changes |

The counts are callgrind's, on a hand-written Rust sum over a balanced tree of
131 071 nodes, `opt-level = 3`. The base is the same sum without a check.

## 4. Decision

Option C (owner, 2026-12-23). A lost because it hands the developer a failure
that nearly never happens; B because the shallow recursion pays for the deep
one.

### D1 — The first step that holds is taken, for each cycle of calls.

1. **A loop**, where a self call is the last thing done, the one recursive
   field of a returned constructor, or whose result is added to or multiplied
   (ADR-tail-calls-v1 D1, D2, D5).
2. **The way back in the old nodes**, where a tree is rebuilt whose old form is
   dead. It follows the reuse of a node's memory (#4760, #577).
3. **Proved to fit** (D2 to D5): nothing at run time.
4. **The stack goes on in memory**, for what is left.

A program writes nothing for any of them. `--stack` names the step of each
recursive function.

### D2 — The height of a value is a number of the proof.

The **height** of a value of a type that reaches itself is 0 where it holds no
further value of the type, else one more than the greatest height among those
it holds, directly, in a list, a map or an option, or through another type. The
walk holds it of a path as it holds a list's length: a whole number, never
negative, gone when the path is changed. It has no syntax, and no build
computes it.

* **Taken apart:** a part a `match`, a field or a `for` hands out is at least
  one lower than the whole.
* **Built:** a constructor's height is one more than the greatest of its parts',
  so a rebuild keeps a bound its parts have.
* **A list of such values** has one bound for all its elements, kept by what is
  pushed.

### D3 — A height crosses a call as other found facts do.

A callee's result is found to be no higher than a parameter, or than a
parameter and a constant (`up(t)` than `t`), or than a constant less a
parameter (a reader called with the depth it stands at). It is
ADR-prover-found-facts-v1 D8 with the height as one more number: assumed at the
recursive call, proved at every return. Going in, D11 carries a bound all
callers prove. A bound on the height of a `pub` function's result goes into the
ledger, so a package's reader bounds the value in the program that uses it.
This is an exception to D14 there (derived is not promised): a package that
later reads deeper values makes its users' functions take another step, never
an error.

*Amended 2026-12-25 (#4793):* the ledger's column is `height`, a number or a
parameter no lower than the result; a relation to a depth stays in the package.
A file reads it, and the parts of the types, of the packages it uses itself
(`use json`). A type of `std` has no height: its ledger entry says what a
caller needs, not all it holds.

### D4 — A reader's limit is where the height of outside data comes from.

A reader that has a limit counts the nesting and throws past it: `json::parse`
with its own, `yaml::parse` with the caller's `Limits.depth`, a grammar with the
`depth:` of its call. The result is then found to be at most that high, by D3;
nothing is declared. The caller handles the failure where it already handles a
text that is not valid. A grammar called without `depth:` has no such limit
(D7), and the height of its result is not known.

### D5 — The size of a frame is read from the build, never estimated.

`rustc` reports each function's stack bytes when asked with `-C
remark=prolog-epilog`, on the stable toolchain, for x86-64, aarch64 and wasm32,
also with link-time optimisation. The need of a recursion is its proved depth
times the frames of one way round its cycle, the largest where there are
several, plus what the deepest call still calls, plus a reserve for foreign
code. The functions of the cycle are those of the built program: a call the
lowering wraps (a region of the task's block opened around a rebuild) counts
with its wrapper, and one `rustc` put into its caller counts there. It must be
below the smallest stack the function can run on, which is a
worker thread's unless it is only reached from `main`.

The report comes after the code is made. So a build takes step 3 for a cycle
whose depth is proved, reads the sizes, and compares. Where the need does not
fit, that cycle takes the next step and its crate is compiled a second time.
The sizes are kept with the build's cache, so only a changed function asks
again. A frame that cannot be read (a call through a value with unknown
targets, a function the system supplies) makes the step not hold.

### D6 — The stack goes on as far as half of the free memory, and what it took goes back.

Step 4 is the system's own stack, asked for larger (owner, 2026-12-24, #4795).
Memory is only used where a call touches it, so a large stack costs addresses,
not memory, and the functions stay as they are: none gets a check.

* **Only a program that needs it.** The ledger's `reaches` (ADR-threads-v3 D9)
  has the part `"stack"`: the function can reach a cycle of calls that is no
  loop (D1, step 1), or makes a value of a type that holds itself, in a form
  that can hold a further one, since its drop, copy and comparison are such
  cycles. The generated `main` asks for the stack where its own `reaches`
  says so. Every other program is generated as before.
* **A loop that may start again as a recursion** (ADR-tail-calls-v1 D5) raises
  the limit where it does, so its program is generated without it. A thread
  cannot raise its own: `reaches` has the part `"stack-again"`, and a `main`
  that reaches it and tasks sizes its threads.
* **The limit is half of the memory that is free when the program starts**, in
  the machine or in the container, whichever is less (owner, 2026-12-26, for
  the rule of D8). The machine's whole memory, as it was built first, let a
  recursion without an end use it up, and the system may then end other
  programs. The free memory is asked for once, at the start; D8 asks again on
  the way down.
* **`main`:** the soft limit of the first thread's stack is raised to that half,
  or to the hard limit where that is less. The kernel holds
  the stack against the limit of the moment, so no thread is started. How far
  it then gets is the room below it, which the system places at random.
* **Threads that run the program's functions** (the task pool, the pools of a
  walk, the stand-in, a library's own) share such a half, taken when the first
  of them starts: each gets a stack of its share. Where the system refuses a
  stack of the free memory, a limit is set on this process, and a stack takes
  from the heap: the largest size it gives is looked for by halves, and half of
  that is shared. A `stack_bytes:` the program
  wrote stays what it is.
* **What a deep call took goes back when its thread goes to sleep**: at a wait
  of the executor and of the pool, after a task or a walk on `rayon`'s threads,
  before a wait for a child or for standard input. The thread asks the system
  whether the page 1 MiB below its frame is in memory; only then the pages below
  the last 64 KiB are given back. A program that never goes that deep pays the
  question.
* **A child starts with the limit the program was started with.**
* **The end of the room** ends the program as before, with the same sentence.
  A recursion that D8 looks at ends its task before that.
* All `unsafe` is in two crates by ADR-218, `stack-return` and `stack-limit`;
  the sizes and depths are Nikaia (`runtime/deep_stack.nika`).

Linux on 64 bits. macOS and Windows keep today's stacks until their part is
built, and a WebAssembly module has no say over the engine's stack. A function
of a library that C calls runs on its caller's stack, whose size is the
caller's.

A stack of its own in the heap, with the function cut into states, stays open
for WebAssembly. It was not taken here: it changes every such function's code,
and the system's stack needs none of it.

### D7 — A grammar has no fixed limit: it throws before its stack runs out.

A rule that reaches itself consumes at least one byte per level, so a text
nests no deeper than it is long. That makes the common case free:

1. **One comparison before the parse.** The length of the text times the stack a
   level takes (D5) against the stack that is left. Where it fits, the parser
   runs as it is, with nothing added to a level. A `@stream` entry compares per
   item, with the bytes it holds of it.
2. **A second version of the rules that reach themselves**, for a text the
   comparison cannot vouch for. It looks at the stack at each level.
3. **A parse error before the stack is full**, at the latest at half of the
   machine's memory. It is an ordinary one: the `catch` around the parse sees
   it. The program ends only where the machine has no memory left.
4. **A limit where the caller wants one**: `Nest::top(text; depth: 500)`. A text
   from outside can take several hundred times its own size in stack, and the
   caller is the one who knows where the text comes from.

A grammar with no rule that reaches itself has none of this. `json` and `yaml`
keep the limits they have.

Refused:

* **A default limit** (512, say): it refuses texts that parse without it, and
  the depth a program needs is not the grammar's to guess.
* **The limit written at the grammar**: a library would fix it for its users.
* **A count only where a program names one, and nothing else**: the parse would
  still end the program where nobody thought of it.
* **The look at the stack in every parse**: the common text would pay for the
  rare one.

### D8 — A recursion with no value behind its levels looks at its stack, and ends its task.

`f(n - 1) + f(n - 2)` with an `n` from outside, or a recursion without an end:
nothing in memory stands behind the levels, so step 4 alone would only take the
machine's memory with it.

1. **Which functions.** Those of a cycle that is no loop (D1, step 1), whose
   depth is not proved to fit (step 3), and that is not shown to go to a lower
   part of a value (D2) each time round. Every other function stays as it is,
   and a program without such a cycle has none of this.
2. **One comparison a call**, of the stack pointer with a mark of the thread:
   about 1.5 instructions (11.75 against 10.25 a node, section 3). One function
   of the cycle that every way round passes is enough.
3. **At a mark the runtime decides**, and sets the next one deeper. The first
   mark lies where a thread's stack ended before step 4, so a shallow recursion
   never asks.
4. **With a memory budget**, the stack counts with what the task's block holds,
   and the budget is the limit.
5. **Without one, the limit follows the memory that is free at that moment**:
   the recursion goes on while the stack it has taken is at most half of what
   is still free, in the machine or in the container, whichever is less. That is
   at most a third of what was free before it. It is asked again at each mark,
   so it gets smaller when other tasks or programs take memory.
6. **The end is `task::OverBudget`** (ADR-async-v7 D19): the task unwinds and
   its cleanups run, whoever started it handles the error, and `main` ends with
   its message.

Refused:

* **A fixed part of the machine's memory** (half, say; owner, 2026-12-26): it is
  too much on a machine whose memory others use.
* **Nothing at run time**: the system ends this program or another one, with no
  message.
* **An error while building** unless the depth is proved: it refuses programs
  that are correct.

The look at the memory that is free and the comparison are platform primitives
(ADR-platform-layer-v1); which functions compare, where the marks lie and when
the recursion ends are Nikaia.

## 5. Consequences

* A recursion without an end ends its task with an error, before the machine's
  memory is used up (D8). Until D8 is built it ends the program, with the
  message of an overflow, at half of the memory that was free at its start
  (D6); a deep walk of a value ends there too.
* The common recursion, over a value a reader bounded or one the program built
  to a known height, is as fast as before and cannot overflow.
* A value from a grammar called without `depth:` has no known height (D7): a
  recursion over it that is no loop takes step 4.
* A program with a grammar whose rules reach themselves holds those rules twice.
* A build may compile a crate twice. That happens only where a proved depth
  does not fit, and once.
* The prover learns the height (D2, D3). Today it finds that a function's
  result is at most its argument, but not through a recursive call.
* Limits of readers become part of a program's proof: raising one may move a
  function from step 3 to step 4.
* The work: what the prover learns is #4790, #4791, #4792 and #4793; the bytes
  in the report are #4797; the first step is #4761; a grammar's `depth:` is
  #4794, its two versions are #5359; the look at the stack (D8) is #4796.

## 6. What this does not decide

* **The stack on macOS, on Windows and in WebAssembly** (D6): each asks for
  another way.
* **wasm32.** A module has no say over the engine's own call stack, so step 4
  is not open to it; steps 1 to 3 are.
* **The compiler's own walks** (drop, clone, `==`, hash) of a deep tree:
  #4595 and #4774.
