# ADR-exit-v1: `process::exit` ends the program past every `catch`, and only the program may call it

**Status:** Accepted
**Date:** 2026-12-28
**Answers:** how a program ends, with which status and what still runs
then; what a `catch` does with the end of the program when the call it
guards comes from another package; whether errors have two classes; who may end
the program; how a caller sees that a call can panic or exit; what `Ctrl-C` and `SIGTERM`
do (#6004)
**Supersedes:** two records whole, so that the end of a program has this one:
[ADR-343](adr-343.md) (D1 is D8 here, D4 is D9; D2, D3 withdrawn) and
[ADR-345](adr-345.md) (D4 is D8 and D10 here; D1, D2, D3, D5 replaced by D1,
D2, D5). Both stay in place until this is built (section 6)
**Changes:** the `?` of [ADR-async-v7](adr-async-v7.md) D35; what is said of a
*fatal* error in [ADR-346](adr-346.md) D5, D6, D7, [ADR-patterns-v1](adr-patterns-v1.md) D34,
[ADR-351](adr-351.md) D5, D6, [ADR-357](adr-357.md) D1,
[ADR-catch-1](adr-catch-1.md) and [ADR-never-v1](adr-never-v1.md) D8
**Related:** [ADR-297](adr-297.md) D5, D8 (the drain, `cleanup-deadline`);
[ADR-never-v1](adr-never-v1.md) (`-> never`);
[ADR-net-serve-v1](adr-net-serve-v1.md) D12 (a panic ends its task);
Part I 6.4, 7.1, 7.2, 8.2; Part III 17.1, A.2

## 1. Question

**Is the end of a program an error?** ADR-345 said yes, a *fatal* one, which a
`catch` takes only by name. That makes two classes of error, and neither
`throws` nor `catch` shows which one is meant: `load() catch { 0 }` reads as if
nothing could leave it, yet the function around it has to say `throws`. A
package that begins to throw a fatal error breaks callers that had handled
everything. The only fatal type in use is `process::Exit`; every other
`impl Fatal` in the repository is a test of the feature.

## 2. How others do it

Read on 2026-12-28; a cell without a source is marked.

| Language | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `process::exit` ends the process at once; anyone may call it | no destructor runs, on any thread; the lint `clippy::exit` is opt-in | [std](https://doc.rust-lang.org/stable/std/process/fn.exit.html), [clippy](https://rust.googlesource.com/rust-clippy/+/refs/heads/beta/clippy_lints/src/exit.rs) |
| Go | `os.Exit` and `log.Fatal` end the process at once | deferred functions do not run; "only in `main`" is advice | [article](https://dzone.com/articles/the-dangers-of-fatal-logging), [issue 42078](https://golang.org/issue/42078) |
| Python | `sys.exit` raises `SystemExit`, outside `Exception` | a bare `except:` takes it; in a thread it ends the thread only, silently | [discussion](https://discuss.python.org/t/systemexit-handling-ambiguity/21777), [issue 6634](https://bugs.python.org/issue6634) |
| Ruby | `exit` raises `SystemExit`; `ensure` runs | it can be rescued; an exception raised in an `ensure` replaces it and the exit is lost | [Kernel#exit](https://apidock.com/ruby/Kernel/exit), [forum](https://www.ruby-forum.com/t/mri-1-8-6-bug-exit-is-ignored-if-ensure-clause-throws-exception-which-is-caught-by-outer-rescue/157535) |
| Haskell | `exitWith` throws `ExitCode`; `bracket` cleans up | it can be caught; in a forked thread it ends the thread only | [System.Exit](https://hackage.haskell.org/package/base/docs/System-Exit.html), [ticket 3257](https://ghc.haskell.org/trac/ghc/ticket/3257) |
| Java | `System.exit` ends the JVM; a Security Manager could forbid it to a plugin at run time | the Security Manager is permanently disabled since 24; no replacement in the language | [JEP 486](https://openjdk.org/jeps/486) |
| C# | `Environment.Exit` ends the process | a `finally` around the call does not run | [reference](https://learn.microsoft.com/fr-fr/dotnet/api/system.environment.exit) |
| Erlang | `init:stop` ends in order, `erlang:halt` at once | two calls to choose from | [init](https://www.erlang.org/docs/26/man/init.html) |
| Roc | a package has no effects of its own; the platform the application chooses gives them | every effect goes through the platform | [platforms](https://roc-lang.org/platforms) |
| Koka | effects are inferred and part of the type; without `exn` no exception leaves | the effect stands in every signature | [paper](https://microsoft.com/en-us/research/wp-content/uploads/2016/02/koka-effects-2013.pdf) |

Two camps: ending at once loses the cleanups (Rust, Go, C#); ending through an
exception runs them but lets a handler or a failing cleanup swallow the end
(Python, Ruby, Haskell). None of those read refuses `exit` in a dependency
while building; Roc comes closest.

## 3. Options, weighed

| Option | Why it lost, or won |
| :--- | :--- |
| **A** Keep ADR-345: a fatal error passes a `catch` that does not name it | two classes nobody sees in `throws` or `catch`; a handled call still makes its function `throws` |
| **B** Write the class: `throws fatal` | reads as "both" as easily as "only fatal"; a second word on every signature for one type of `std` |
| **C** `exit` an ordinary error | `catch { 0 }` swallows the end of the program |
| **D** End the process at once, as Rust and Go | buffered output and locks are lost, unseen where it is caused |
| **F** `main` returns its code (`fn main() -> i64`) | code deep in the program would have to carry the number back by hand through every signature |
| **E** One class of error; `exit` is an ordered end beside it, as a panic is beside it, and only the program may ask for it | chosen |

## 4. Decision

### D1 — There is one class of error.

The trait `Fatal` goes. `throws` and `catch` speak of every error alike: a
`catch` without `match`, or with `else`, takes everything that arrives, and a
function whose failing calls are all handled needs no `throws`.

### D2 — `process::exit(code)` is no error: it ends the program in order.

It is `-> never` without `throws`. No `catch` takes it, and there is no
`process::Exit` to name in one.

### D3 — Every cleanup runs, as for an error, not as for a panic.

The frames an exit leaves drop their values in order, and their `cleanup`
runs, the pausable ones included; then comes the end of D8. A panic runs no
pausable cleanup (Part I 6.4); an exit is not a bug, so nothing buffered may be
lost to it. The panic hook does not run.

### D4 — Nothing that fails on the way replaces an exit.

A cleanup that throws or panics while an exit is under way is reported on
standard error; the remaining cleanups run and the code stays. A second
`exit` from a cleanup is ignored: the first code counts.

### D5 — In a task, an exit ends the task and goes on through its joiner.

The task's cleanups run. Where the task is joined (`join`, an `async` form, a
group, a scope, a supervisor, which does not restart it) the exit continues in
the joiner, towards `main`; it is never `task::Crashed`. A detached task has
no joiner: its exit ends that task only, `main` runs on to its own end, and the
program then ends with that code in place of `main`'s; of several the first
counts. An exit of a detached task that comes after `main` has ended, during
the drain, no longer changes the status.

### D6 — Only the program may exit.

A call of `process::exit`, or naming it as a value, is allowed in the package
that is built as the program, its tests and scripts included. In a dependency,
and in a package built as a library, it is refused while building, called or
not (`NK2608`). A package that wants to stop throws an error, and the program
decides. A function the program hands to a package may exit: that is the
program's own decision.

This is no wall against foreign code: an `extern "C"` function can end the
process, and a panic is not covered (in a task it is `task::Crashed`). It is
one check while building, with no permissions to administer and no cost at run
time. Java had the wall, the Security Manager, and took it out as too costly
for what it protected. Who runs code they do not trust runs it as a process of
its own.

### D7 — The ledger says for every function whether it can panic and whether it can exit.

Beside `panics` stands `exits`. Both have an answer for every function, and
`?` is gone from ADR-async-v7 D35:

* a Nikaia function: derived over its calls; a gap in that walk is a defect of
  the compiler and stops the build, it is not an answer;
* a call through a function value: `from(p)`, settled where the value is known;
* a trait's method: settled by the type that implements it;
* a `dsl` block: the answer of the code it generates;
* a function of `std` without a Nikaia body: its line in `std.contracts` says
  it; a missing line is an error when `std` is built;
* a function of a foreign Rust crate: its description says it; a call of one
  that does not is refused (`NK2609`);
* `extern "C"`: fixed as *can panic, can exit*. It is the only such case.

### D8 — A program ends in one order, whether `main` returns, fails or exits.

1. The values of `main`'s frames, and of the frames an exit leaves, die in
   order, their cleanups with them.
2. Unjoined tasks run to their end, and parked cleanups run.
3. The process ends with the status of D10.

Steps 1 and 2 stand under `cleanup-deadline` (ADR-297 D5, D8). A panic hook is
not called for an exit.

### D9 — The code is an `i64` from 0 to 255.

A constant outside that range is refused while building (`NK1116`); a computed
one panics at the call. An operating system cuts the number to one byte, so
`256` would arrive as `0`, a success.

### D10 — The status says which end it was.

| End | Status |
| :--- | :--- |
| `main` returns | 0 |
| `process::exit(code)` | `code` |
| any error leaves `main` | 1, the error printed |
| the program's arguments do not parse | 2 |
| `cleanup-deadline` expires | 70 |
| a panic leaves `main` | 101, the panic's message printed |

Where a panic is a trap (`wasm32-unknown`) there is no status; the caller gets
`E_PANICKED` (Part III A.2).

### D11 — An exit travels in the generated code as an error does.

A function whose `exits` (D7) is *yes* returns the exit to its caller, frame by
frame, up to `main`. The source shows none of it: no `throws`, and no `catch`
sees it. A function that cannot exit carries nothing. It is never an unwinding
panic, so every target takes the same way, the browser included, where the code
goes to the JavaScript that called the module.

### D12 — `Ctrl-C` and `SIGTERM` are the operating system's, unless the program waits for them.

A program that says nothing about them is ended by the operating system at
once, in the middle of a calculation too, as in Rust, Go and C. No cleanup
runs, and D8 does not apply; the status is the operating system's (a shell
shows 130 and 143).

A program that wants to act on them calls `process::stop_requested()`, which
pauses until one arrives and gives back which one it was:

```nika
async(race) {
    serve(app)
    process::stop_requested()
}
save(state)
```

* Only while a call waits does the program take the two signals from the
  operating system. When the call ends, by a signal or by being cancelled, they
  are the operating system's again: a second `Ctrl-C` during `save` ends the
  program at once.
* The signal ends nothing by itself. What follows is the program's code, and
  a calculation that shall stop then has to be written so.
* The signals belong to the whole process, so only the program may call it, by
  the rule and the code of D6 (`NK2608`).

## 5. Reasons

* **D1, D2:** the second class existed for one type. Taken out of the errors,
  that type needs no rule in `throws` or `catch`, and a handler means what it
  says.
* **D3, D4:** Rust, Go and C# lose the cleanup, Ruby loses the exit. Neither
  loss is seen where it is caused.
* **D5:** Python's and Haskell's exit dies in its thread, and both have it on
  record as a surprise.
* **D6:** a framework that runs foreign code cannot protect itself at run time
  without catching an exit, which D2 forbids; so the promise is made while
  building. Go's and Rust's advice says the same and is not checked.
* **D7:** "unknown counts as yes" hides what the compiler does not know behind
  an answer that looks like one (owner, 2026-12-28).

* **D8:** an exit that ended otherwise than `main` does would make a program
  lose data by the way it ends.
* **D9:** a wrong code that reads as success is the worst answer a tool can
  give.

* **D10:** 101 tells a bug from an error that `main` let out, and the tests of
  stops already expect it (ADR-testing-v1 D5).
* **D11:** a panic runs no pausable cleanup, and on `wasm32-unknown` it stops
  at once and runs none; the way of an error does both on every target.
* **D12:** the operating system can stop a calculation because it needs no help
  from it; a program that takes the signal itself has to ask, and a loop that
  never asks runs on, in Rust and Go as here. An ordered end as the default
  would bring that to every program, so only who asks for the signal gets it
  (owner, 2026-12-28).

## 6. Consequences

* ADR-343 and ADR-345 describe what the compiler does until this is built. The
  build moves them to `docs/history/adr/`, and every citation of them here.

* `throws` disappears from functions that had it only for `exit`.
* **What it costs:** the signature no longer shows that a function may end the
  program; the ledger does. A program cannot catch its own `exit`; a test of
  code that exits runs it as a process.
* A description of a foreign Rust crate has two answers more to give. How many
  existing descriptions lack them is not counted.
* A new version of a package cannot begin to end its callers' programs.

## 7. What this does not decide

* Signals other than `Ctrl-C` and `SIGTERM`; `SIGQUIT` shows the tasks
  (ADR-tasks-view-v1).
