# ADR-async-v7: Every Task Is Started by `async` in a Group It Does Not Outlive; `async e` Is Waited For Where Its Value Is First Needed, a Handle Is Asked For by an Option, and Fan-Out Over a Collection Is the `par_iter` Chain

> **Note (ADR-threads-v3, 2026-12-01):** the build switch `user_parallelism` (`user-parallelism`) this record names is removed by [ADR-threads-v3](adr-threads-v3.md): there is one build, `user-pool` sets at run time how many threads run the user's code (one included), and each value's count and lock come from the crossing analysis. D20 is reworded: a task runs in parallel only at more than one worker. The text below keeps the switch as it stood.

**Status:** Accepted
**Date:** December 13, 2026 (D51 rule 5 addendum, supervisor, #3710); December 9, 2026 (D51 added, replacing D50, owner, #3517); December 8, 2026 (D48 added, owner, #3505; D49 and D50 added, owner); December 5, 2026 (D46 added, owner, #3146; D47 added, owner); November 29, 2026 (D43 added, supervisor, #2884); November 28, 2026 (D42 added, supervisor, 2026-11-23, #990; the consolidation, #904, by ADR-decision-records-v2 D4); the other decisions October 30, 2026 (owner's decisions on [#983](https://github.com/Nikaia-Foundation/Nikaia/issues/983))
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); D1-D42 keep their numbers; read them only for how the decision was reached
**Answers:** what a program writes to run work beside the code that follows it - one value, a task it may wait for, cancel or let go, work over every element of a collection - without coloring functions and without `await`; and what rules every such task follows, whatever form started it
**Supersedes / Related:**
[ADR-292](adr-292.md) D2-D4, D9, D15, D16 and §6 (changed: the joining form is `async`, D5-D9; D1, D5, D6, D8, D10-D14 and D17-D20 stand and are read for `async`);
[ADR-346](adr-346.md) D1-D6 (every task error has a receiver; they hold for `async(detached)`, D13; D3, D4 changed by D17), D7 (changed by D21);
[ADR-235](adr-235.md) D1, D2 (changed: a `par_iter` lambda may pause, D24; a write to an outer name is still `NK2107`);
[ADR-327](adr-327.md) D5-D7, D9, D10 (a block per task; D6 changed by D19);
[ADR-net-serve-v1](adr-net-serve-v1.md) D9, D10 (admission by an exchangeable strategy and the ceilings the runtime enforces, taken for every task, D18);
[ADR-328](adr-328.md) D1, D7, D8, D10 (supervisors are a policy, D4; a crash is an error to the waiter; a pausing child task is polled by its group, D20);
[ADR-276](adr-276.md) D13 (no loop has a value, D30) and D16 (a task is a boundary no jump leaves, D10);
[ADR-277](adr-277.md) D16 (a task is a block, not a callable);
[ADR-lambdas-v2](adr-lambdas-v2.md) D2 (no scope lambda is a once-parameter any more);
[ADR-372](adr-372.md) D9 (`fold`'s `step` and `merge` may change their first argument);
[ADR-298](adr-298.md) D1, D7, D8 (`async` is reserved because a construct uses it; `spawn` is released once the move is built, D13);
[ADR-288](adr-288.md) D1, D32 (`sync`; a body holding an `async` form pauses; `NK2211`, of which `NK2119` is the shape for a `par_iter` lambda);
[ADR-055](adr-055.md) (pausing is inferred; `async` in the emitted Rust is the language below's and unrelated to the word here);
[ADR-280](adr-280.md) D21 (the `secondary` list);
[ADR-297](adr-297.md) D4, D5 (a cleanup's failure attaches; parked cleanups);
[ADR-005](adr-005.md) §1 Group B (the crossing check a child task does not meet);
[ADR-037](adr-037.md), [ADR-303](adr-303.md) (`user_parallelism`; I/O the runtime performs is not user code);
[ADR-258](adr-258.md) D1-D4 (the four weights);
Part I 3.3, 5.3, 5.4, 7.1, 8.1, 8.1.2, 8.2, 8.3, the reserved words; Part II 11.2, Chapter 12, 12.2, 12.4-12.8; Part III 13.3b, A.2, 17.1's `std::task`, the `@detached` row, C.4, C.5, the `NK21xx` and `NK22xx` rows, `--overlaps`

## 1. Question

**What does a program write to have work run beside the code that follows it,
and what rules does that work follow?**

The work comes in four shapes: one value computed while other code runs; a
task the program may wait for, cancel, start later or let outlive the code that
started it; the same work over every element of a collection; and a race, a
restart policy or one task per connection, which `select`, supervisors and
`serve` provide. Each needs to say where it is waited for, what it may borrow,
where its failure goes, what memory it uses and how it is cancelled. Answered
form by form, the same few facts get a rule each time, and the rules drift
apart: a body accepted in one form and refused in another, two cancel
spellings, a time limit that counts from two places.

## 2. How others do it

All rows are from memory, not checked against a current manual.

| Language / tool | Its answer | What it costs there |
| :--- | :--- | :--- |
| Swift | child tasks (`async let x = f()`, read with `await x`; `TaskGroup.addTask`) are bound to their scope and may borrow; `Task { }` and `Task.detached { }` outlive it and give a handle with `.value` and `.cancel()` | colored functions (`async`, `await`); an `async let` not awaited is cancelled at scope end and its error dropped; a group's results come in completion order |
| Kotlin | `async { f() }` is an expression yielding a `Deferred<T>`, `launch` a `Job`, both children of a `CoroutineScope`; `CoroutineStart.LAZY` starts on `start()` | `suspend` colors; a value is read through `await()`; the first failure cancels the siblings |
| Trio (Python) | only nurseries, `n.start_soon(f)`; all failures as one `ExceptionGroup`; to outlive a function a task is started in a nursery passed in | a nursery object in every signature that starts work; values by side effect |
| Go | `go f()`; `errgroup.Group` with `SetLimit(n)` and `Wait()` returning the first error | no values, no structure; races found at run time if at all |
| Rust | `std::thread::scope` borrows, `spawn` needs `'static`; tokio `JoinHandle::abort()`, `buffered(n)`; Rayon `par_iter` with adaptive splitting | the borrowing form and the free one are two APIs; Rayon and tokio are two pools the program mixes by hand |
| C# / .NET | one `Task` for everything; `Parallel.ForEachAsync` runs one body per element where it awaits and the sync `Parallel.ForEach` chunks | no lifetime guarantee; an unobserved task's error is lost; colored |
| Cilk | `cilk_for` is the spawn mechanism plus a grain the runtime picks; a fold is a reducer | no pausing on I/O, so it never has to choose the execution |
| Erlang / OTP | one kind of process; supervisors and links are policies over it | nothing is borrowed, everything is copied |
| Haskell `par` | sparks evaluated beside the expression that uses them | no handle, no cancel; pure values only |

**What transfers.** Kotlin's and Trio's point that a task's lifetime is *which
group it is started in*, not a second kind of task; Erlang's, that a supervisor
is a policy over that one kind. Kotlin's expression form and lazy start;
Swift's split of a child handle from a detached one; the spark's point that a
value started beside its use needs no handle. Go's and Rust's limit; Trio's
list of every failure. Cilk's and Rayon's point that a data-parallel loop is
the task mechanism plus a grain, and C#'s that the choice between pieces and
one task per element follows whether the body waits - which this language knows
without a keyword (the ledger, Part II 12.1). C#'s stitched traces across a
wait, and V8's rule that the success path pays nothing for them.

**What does not.** The coloring: pausing is inferred here (Part I 8.1,
ADR-055), and a caller does not change when a callee starts to pause. Swift's
cancel-and-drop at scope end and C#'s lost errors: every error has a receiver
(ADR-346 D1). Completion order: the written order is the only reproducible one
(ADR-292 D5). Go's and C#'s absence of structure, and Trio's nursery in every
signature.

## 3. Options, weighed

| Option | Why it lost, or won |
| :--- | :--- |
| **One model, one word, an expression prefix** (§4) | **won**: one rule set for every task; one word, `async`, standing where an expression stands, so a value needs no name and no handle; the rare cases (a handle, a late start, a task that outlives its group) are options; fan-out is the one chain that can also say `filter`, `fold` and pieces of `Bytes` |
| **A form per need**, each with its own rules | **lost**: the same facts written five times and already diverging (a body that prints accepted in one form, refused in another; two cancel spellings; `within:` counted from two places) |
| **The word before a statement** (a binding, a loop, a block) | **lost**: a binding becomes the only place a value can start, so `f(async g(), async h())` would need two names, and a handle form would stand before a `let` whose value is not what the `let` binds |
| **A wait marker at the use** (`await x`) | **lost**: the compiler already knows the wait point; the marker is noise and invites `await` on calls, the coloring this language refused |
| **Every form hands back a handle** | **lost**: a `join()` at every use is that same `await`, and the common case pays for the rare one |
| **The lifetime inferred from use** (a task becomes free when its value leaves the group) | **lost**: whether a line borrows would depend on a later line, a `return` added at the bottom would move captures at the top, and an unbound task could not say "detached" at all |
| **A loop form for fan-out beside `par_iter`** | **lost**: two spellings and two rule sets for one idea; the chain already says what a loop cannot (`filter`, `fold`, `par_pieces`) |
| **One loop form, `par_iter` removed** (a fold by a reducer) | **lost**: removes a built and tested form, and a reducer is a value the body writes, an exception to `NK2107` |

## 4. Decision

### The model

### D1 - Every task is started in a group and lives at most as long as the group.

A **task** is whatever runs beside other code: what an `async` form starts, a
`select` arm, an element of a `par_iter` chain that runs as one, a
supervisor's child, a connection under `serve`. It is started in a **group**
and ends before the group does. A **child task**'s group is a block
(`async { }`, the innermost block, `select`) or a call (`par_iter`,
`supervisor::run`, `serve`); a **free task**'s group is the process, which
nobody waits for but `main`'s drain (Part III A.2).

### D2 - One capture rule: a task borrows what outlives its group and takes what does not.

A child task borrows what was bound outside its group and takes what was bound
in a block that ends before its group does, an enclosing block's own names
among them. For a free task every local ends before the process does, so it
takes everything it uses: Part I 8.3's move, with `NK2101`, is this rule where
the group is the process. A child task may borrow because nothing outlives its
group, so the crossing check of a free task has nothing to do (ADR-292 D4).

### D3 - Every task has a memory block and ends in one of four ways, and its end goes to the group's receiver.

Each task allocates from a block of its own (ADR-327 D5). It ends with a value,
a failure, a crash (`task::Crashed`) or a full block (`task::OverBudget`, D19),
and that end reaches its group's receiver: the wait point or the join (D22),
the group's end (D21), the supervisor's policy, the protocol, standard error
for a free task nobody joins (ADR-346 D6). Only a crash cancels the siblings of
a child task.

### D4 - Each form states only its group's policy; the rules are written once.

| Form | Its group | Policy |
| :--- | :--- | :--- |
| `async` (Part I 8.1.2) | the enclosing `async { }` or block | wait for all, keep every failure |
| `par_iter` (Part II 12.6) | the call | per element: results in input order, every failure kept (D26) |
| `async(race)` (Part II 12.4) | the block | the first to end wins, or the first value with `task::Race::FirstOk`; the rest are cancelled (D44) |
| `supervisor::run` (Part II 12.8) | the call | restart by strategy and policy |
| `serve` (ADR-net-serve-v1) | the server | one per connection, by admission |
| `async(detached)` (Part I 8.2) | the process | nobody waits but `main`'s drain; a bound handle is the receiver |

Part I 8.1.2 states the model - group, capture, block, four ends, receiver -
and every other section that starts tasks (8.2, Part II 12.4, 12.6, 12.8, the
`serve` text) states its policy and refers to it. `async` and `select` are the
pair of ADR-292 D15: both start every task; `async` keeps every result,
`select` the first. D44 makes the race a policy of `async`: `async(race)`.

### Starting a task and waiting for it

### D5 - `async` is a prefix of an expression, and it colors nothing.

`async` stands where an expression stands: on the right of a `=`, as an
argument, as an operand, or as an expression statement. It never stands before
a `let`, a loop or a function's declaration: whether a function pauses is
inferred, there is no `await`, and a caller does not change when a callee
starts to pause. `async fn name(…)` is refused (`NK2115`), and the message says
that pausing is inferred. `async` is a reserved word because this construct
uses it (ADR-298 D1, D8). Options are written in parentheses directly after the
word, without a positional zone: `async(limit: 4) { … }`,
`async(detached) fn { … }`.

### D6 - `async e` starts at once and hands back the value, waited for where the value is first needed.

```nika
let user = async db::load_user(id)
let rights = async db::load_rights(id)
let prefs = cache::load_prefs(id)      // runs while both loads are in flight
render(user, rights, prefs)            // waits for both, then runs
```

The task evaluates `e`. What runs between its start and its wait point is its
**window**. The wait point is where the value is first needed:

* **A binding** (`let x = async e`): before the first statement of the
  binding's block that names `x` anywhere in it, nested blocks, loops,
  branches and lambdas included; the wait is there whether or not the branch
  that names `x` is taken. A statement is never split by the wait, so the
  window of a binding is a list of whole statements. A `let` pattern (ADR-patterns-v1)
  and a written type are taken as `let` takes them; the first statement naming
  any of the names waits. A binding nothing names is waited for at its group's
  end.
* **An argument**: before the call that receives it. `f(async g(), async h())`
  runs `g` and `h` beside each other and calls `f` when both are done;
  `f(async g(), h())` runs `g` while `h()` computes on the main line.
* **An operand**: before the operation. `let t = async a() + async b()` runs
  both and adds.
* **A tuple**: `let (a, b) = (async g(), async h())` runs both; each part is
  waited for where its name is first named.

The callee of `f(async g())` never sees a pending value: it gets a plain `T`,
so no function is colored and no signature changes. There is no handle, so the
value form cannot be cancelled (D14).

### D7 - A task with nothing beside it is refused, and what runs beside is checked.

An `async` form whose window is empty is `NK2110`: `f(async g())` with no other
argument computed beside it, `let x = async g()` named in the very next
statement, `async g()` as the last statement of its group. The help removes
the word.

Tasks start in the written order, left to right, and the main line goes on
after each start. ADR-292 D3's touch-set check runs, pair by pair, between what
runs beside: a bound task against every statement of its window, another
task's start included; the tasks of one call's arguments against the arguments
computed on the main line; the operands of one operation; the tasks of one
group against each other. A pair that meets on a resource is `NK2104`, and the
message names it. A task the compiler cannot account for is not refused
(Part III C.4). A binding the window changes and a task names is `NK2104` (D8).
A task that changes a name bound outside it is `NK2107`.

### D8 - A pending value named inside another task is waited for in that task.

```nika
let a = async load(id)
let b = async enrich(a)                // b's task waits for a; the main line does not
show(b)
```

Ownership follows the rules every other use follows, applied to the task and
its window:

* **Both read:** `b`'s task reads `a`, and the main line names `a` later. Two
  reads meet on nothing; the main line waits for `a` where it first names it,
  not for `b`. The value lives in `a`'s block and outlives both.
* **The window changes it:** a `mut` method, an assignment or a `mut` argument
  on `a` in the window of a task that names `a` is `NK2104`, naming `a`. After
  the main line has waited for that task, it is allowed. That proof is what
  lets the generated Rust write it: a bound task's rest lives in a cell of
  its block (Part I 8.2), which safe Rust would make borrow `a` up to the
  block's end, so its body is started through the `joined-borrow` crate
  ([ADR-218](adr-218.md) D4), which erases the lifetime of what it borrows;
  `nikaia-std` drops the task at its join or the cell's drain (#3032).
* **The task moves it:** `b`'s task takes `a` by value. `a` is handed to `b`'s
  task where `b` starts; a later mention of `a`, on the main line or in another
  task, is a use after the hand-over (`NK2105`), and the main line never waits
  for `a`.
* **A diamond:** `let b = async f(a)` and `let c = async g(a)` both wait for
  `a` and read the one value. If either moves `a`, the other's mention is
  refused as above.
* **A failure:** where `a` fails, its error is received by the first mention of
  `a` in written order, as a callee's error is its caller's (D22); every other
  task that waits for `a` cannot go on and is cancelled. `a`'s error has one
  receiver; a later read of a cancelled waiter throws an error of its own that
  names `a`'s error as its cause (D41).

### D9 - `async e` as a statement starts a task without a value, waited for at its group's end; `async { … }` is the group.

```nika
async {
    async audit::log(event)
    async metrics::count(event)
    report(event)                       // runs beside both
}                                       // both have ended here
```

A value the statement's task hands back is dropped, as an expression
statement's is. The block's own statements run on the main line, in order;
`async { }` starts nothing by itself. A task started anywhere inside it - in an
`if`, in a nested block that is not itself a group - belongs to the innermost
`async { }` around it in the same function; where none encloses it, its group
is the innermost block that holds the `async` form. It is a block expression:
its value is its last expression's, available once every task has ended. An
`async { }` that starts no task is refused (`NK2111`): it waits for nothing.

### D10 - A lambda after `async` is run, not bound; no jump leaves a task.

`let x = async fn { … }` and `async fn { … }` run the lambda's body as the
task, and `return` in it ends the task with its value. A task of several steps
is written this way; `async { … }` stays the group (D9). A task whose value is
a function is written `let f = async fn { fn { … } }`. A lambda that names an
argument is `NK2103`: a task is handed nothing.

A task is a boundary no jump leaves (ADR-276 D16): a `break`, `continue` or
`return` that would leave the expression of an `async` form is `NK1132`.

### Handles

### D11 - `async(handle) fn { … }` starts at once and hands back a handle bound to the group.

```nika
let h = async(handle) fn { crawl(site) }
index_local()
let pages = h.join() catch { [] }
```

The handle is a `task::ChildHandle[T]`. It borrows, as every child task does
(D2): it needs no `Send` and no heap, because it points at the task's slot in
its group. It has `join()` and `cancel()`, both of which take it, and no
`detach()`: a child handle does not outlive its group. One that leaves its
group - returned past it, stored in a value that outlives it - is `NK2122`. A
child handle that is neither joined nor cancelled is waited for at its group's
end, and its failure goes to the group as an unread failure does (D21); it is
not `NK2109`.

### D12 - `async(deferred) fn { … }` hands back a handle that runs only from `h.start()`.

```nika
let mut backup = async(deferred) fn { copy_all(src, dst) }
if dst.free() > need {
    backup.start()
    backup.join()
} else {
    backup.cancel()
}
```

`deferred` implies `handle`. The task is not started until `h.start()`, which
starts it and keeps the handle. A deferred handle that is not started on some
path, and is not cancelled there, is `NK2121`; a second `start()` on a path is
`NK2121` too, and so is `start()` on a handle that is not deferred, which
started at once. `start()` changes the handle (`start(mut self)`, Part III
B.2), so the handle is bound with `let mut` (`NK1139`, as for every `mut self`
method); `cancel()` takes it, so nothing is asked of it after a `cancel()`
(supervisor, 2026-11-21, by *Language decisions*: the example's earlier form
contradicted Part III B.2, #2644, #2645). A deferred handle's window begins at its `start()`, and the
touch-set check is asked from there.

### D13 - `async(detached) fn { … }` hands back a free handle, which may outlive the group.

```nika
let w = async(detached) fn { watch(dir) }
w.detach()
async(detached) fn { log_forever() }     // unbound: detached at once
```

`detached` implies `handle`. The task is a free task (D1): its group is the
process, so it takes what it captures (D2, Part I 8.3, `NK2101`). The handle is
a `TaskHandle[T]` and has `join()`, `join(within:)`, `cancel()` and
`detach()`; ADR-346 D2-D6 hold for it: a bound handle not taken is `NK2109`, an
unbound one is detached and its error goes to standard error unless the
fallback (D22) handles it. `detached` and `deferred` combine:
`async(detached, deferred) fn { … }`.

`spawn fn { … }` is the earlier spelling of `async(detached) fn { … }`. `spawn`
stays a reserved word, and the form stays accepted with that meaning, until the
move is built (every `spawn` in the repository rewritten,
[#991](https://github.com/Nikaia-Foundation/Nikaia/issues/991)); the commit
that removes the form releases the word (ADR-298 D7) and takes it off Part I's
list.

### D14 - A task is cancelled only through its handle, by `h.cancel()`.

`h.cancel()` stops the task at its current pause, tears down its values and
drops its outcome, a failure included (ADR-292 D13, D14); it takes the handle.
The group's end waits until a cancelled child task has stopped, its cleanups
included, because it may borrow from the group; a pausing cleanup is not
adopted by the runtime as a `select` loser's is. The value form `async e` has
no handle and cannot be cancelled; a program that may want to cancel writes
`async(handle) fn { e }`. There is no cancel function beside the method.

### Options, time and memory

### D15 - Every form that starts tasks takes `limit:`, `within:` and `admission:`.

* **`limit: i64`** - at most `n` tasks of this form are in flight at once; the
  others wait for a place, unstarted, in written order. A task is under every
  `limit` around it. A value below `1` panics, naming the option. It stands on
  `async { … }` and on the `par_iter` chain (D27); on a form that starts one
  task it is refused (`NK2112`). Without it, no number applies: admission
  decides (D18).
* **`limit: 1`** written as the literal runs the tasks one at a time, in order,
  in the background. Tasks that never run at once cannot meet, so they are not
  checked against each other (D7); each is still checked against its window.
* **`within: time::Duration`** - a deadline (D16).
* **`admission: task::Admission`** - the strategy of D18 for this form.

### D16 - `within:` on `async(…)` is a deadline counted from the start, and running out of it is the failure `task::TimedOut`.

```nika
let page = async(within: 5.seconds()) http::get(url) catch { Page::empty() }
```

`async(within: d) …` counts `d` from where the form starts: on the value form,
on the handle forms and on `async { }` alike. When `d` runs out, the form's
tasks still running are cancelled as `h.cancel()` cancels them (D14), and each
ends with the failure `task::TimedOut`. It arrives as any failure does (D22):
where the value is first needed, or at the `join` of a handle; for a statement
form and an `async { }`, at the group's end; for a detached task nobody joins,
at its receiver. Above, the fallback's `Page::empty()` becomes `page`.

**Why.** An option of `async` sits where the task starts and says what holds
for the task; a deadline is such a fact, and running out of it is the task
failing at what it was asked to do. A program that writes a fallback expects it
to stand in for a value that did not come in time. A limit on one wait is not
the task's but the waiter's, and is written where the wait is (D17).

### D17 - `h.join(within: d)` is a limit on this wait; with `on_timeout: task::OnTimeout::Cancel` it cancels the task.

```nika
let h = async(detached) fn { fetch(url) }
let page = h.join(within: 2.seconds()) catch {
    match error {
        task::TimedOut => { println("slow"); h.join() }   // the task kept running
        else => throw error
    }
}
let quick = async(detached) fn { fetch(mirror) }
let other = quick.join(within: 2.seconds(), on_timeout: task::OnTimeout::Cancel) catch { "" }
```

`within:` on `join` is an option of the wait, not of the task: `d` counts from
the call. When it runs out:

* **By default** `join` throws `task::TimedOut`, the task keeps running, and the
  handle stays live: it can be joined again, cancelled, or, a `TaskHandle`,
  detached.
* **With `on_timeout: task::OnTimeout::Cancel`** the task is cancelled as
  `h.cancel()` cancels it, its cleanups run, `join` throws `task::TimedOut`,
  and the handle is used up. The option's type is `task::OnTimeout`,
  `Keep | Cancel`, `Keep` by default, qualified as every `std` option's case is
  (`order: par::Order::Any`).

Both handles take the option (`ChildHandle` and `TaskHandle`). Where the task's
own `within:` (D16) runs out first, `join` throws `task::TimedOut` as well; a
handle still live after it is joined again with the same error, or cancelled,
which does nothing more. The `task::TimedOut` a join's own limit throws is the
join's error, not the task's, which has not failed: it meets a `catch` around
the join and otherwise leaves from it, and no fallback runs for it.

**`NK2109`.** A `join(within:)` without `on_timeout: task::OnTimeout::Cancel`
takes a `TaskHandle` only on its success path, and on a failure of the task's
body. On the path where it throws `task::TimedOut` the handle is still live,
and must be taken on every path out of the handler: in a `match error` arm for
`task::TimedOut`, in an `else` or binding arm that can match it, and in the
whole handler where it does not match on the error. A `join(within:,
on_timeout: task::OnTimeout::Cancel)` takes it on both paths. A `ChildHandle`
left live is waited for at its group's end (D11) and is not `NK2109`.

**Why.** The waiter may want to do something else and come back, and the task,
which another part of the program may also wait for, is not ended by one
impatient waiter unless that waiter says so.

### D18 - Admission, not a number, decides when a task starts.

Without `limit:`, a strategy decides: a value implementing `task::Admission`,
with the shape of [ADR-net-serve-v1](adr-net-serve-v1.md) D9's `net::Admission`
(`decide(ref mut self, load: task::Load) -> task::Decision sync`, on the
runtime's beat). `std` provides the default; a package may provide another;
`admission:` names one for a form. A new task starts only where its block fits
the budget of the task that runs the group and a descriptor is free; otherwise
it waits, unstarted, until a sibling ends. `limit: n` caps on top of the
strategy. What no strategy can change, the runtime enforces (ADR-net-serve-v1 D10): never
more descriptors than the system allows, and at the ceiling a task waits; it
never fails for it.

A strategy is asked on whichever thread polls the task that waits for it: a
task that moves to the pool (D45) carries the gates around it (D15), so the
value given to `admission:` crosses a thread and must be sendable; its
`Shared` fields keep the atomic count ([ADR-037](adr-037.md) D7). A strategy
that is not sendable is refused where it is given, as any value that crosses
(supervisor, 2026-12-06, #3397: it follows from D15, D45 and ADR-037 D7;
owner, 2026-12-06). The places a gate counts cross the same way: where the
compiler moves a task under the gate to the pool (D45), the gate's count is
atomic, since its places are taken and given back on whichever thread a task
starts or ends, in an order only the run decides; where no task under it
moves, the count stays a plain one (owner, 2026-12-06, #3397).

**What this guarantees:** no crash from fan-out, and none from memory a task
allocates through Nikaia. **What it does not cover:** memory a Rust crate or a
C library keeps (ADR-327 D8), other processes, the kernel's buffers.

**Rejected:** a default number, unbounded or `task::cores()` - unbounded fails
at the system's ceiling at run time, and the cores are the wrong measure for
tasks that wait; a configured key - ADR-net-serve-v1 D9 refused one for connections for
the same reasons.

### D19 - A full block ends a task with `task::OverBudget`, and only it.

*Changes [ADR-327](adr-327.md) D6.*

A full block unwinds the task like a panic, from the allocation site, and its
cleanups run. At every boundary it arrives as its own error,
`task::OverBudget`, beside `task::Crashed`: a join throws it, an `async` value
hands it on as any failure of its task (D22), a supervisor counts it in its
child's failures, and `http` under `serve` answers `503` where the response has
not begun. In a group only a panic, a bug, cancels the siblings;
`task::OverBudget` fails only its task. The panic hook does not run for it; it
is reported through the boundary's error, and for an unbound detached task on
standard error (ADR-346 D6). Inside the task it cannot be caught: an
allocation declares no `throws`. A shared value whose block is full is still
poisoned (ADR-327 D6).

**Why its own error:** a full block is load, not a bug; a receiver that can
tell them apart answers `503` or tries later where a panic would be reported as
a defect, and a group that cancelled the siblings of a task that only ran out
of room would turn one refusal into many.

### D20 - How a group runs is ADR-292 D6 and Part II 12.7.

*Reworded by [ADR-threads-v3](adr-threads-v3.md) D6: "where tasks run in parallel" is at more than one worker.*

*Narrowed by D47: "the duration, not the meaning" holds for every end the program reads; after a crash nobody took, what the siblings did by then is not fixed.*

* Where tasks run in parallel, a child task that never pauses (`sync`, Part II
  12.1) runs on the pool beside the main line. It runs from its start where its
  captured values can be copied, moved or shared with it for its run, or where
  the main line does not pause before its value is first needed; otherwise it
  runs from the start of the part of the main line that needs its value. Where
  its value is first needed, the group's thread waits for it. The setting and
  the group change the duration, not the meaning, because D7 and D8 have shown
  the pair meets on nothing (owner, 2026-12-01, option (b+) of "Decision: D20
  pool placement", #3012, built by #3011). A small task (a body with no loop,
  no recursion and no call that is not inlined) and one alone with nothing to
  overlap stay where they start.
* At `user_parallelism = no` a child task that never pauses runs when the main
  line next pauses or waits, so that every pausing task written before that
  point is started first (ADR-292 D6).
* A child task that may pause is polled by its group, on the group's thread,
  and never handed to the runtime (ADR-328 D10), so it cannot outlive what it
  borrows.
* A body holding an `async` form pauses and is not `sync` (ADR-292 D16): a
  written `sync` on it is `NK2202`.
* An `async` form inside an open lock is `NK2203`: its tasks run while the lock
  is held.

### Failures

### D21 - A failure nobody reads waits for the group's end, and every one is kept.

A task's failure is its outcome, received where its value is read or its
handle joined (D22). A failure nobody reads - a statement form, a binding
nothing names, a mention in a branch not taken, a child handle left live - is
received at the end of the group:

* **The group ends normally** (its last statement, a `return`, a `break`): the
  first unread failure in written order - start order - is thrown there, and
  the others travel as its `secondary`, in written order (ADR-292 D5, D9;
  ADR-280 D21). A `return` whose group has an unread failure throws instead of
  returning.
* **The group is left by a failure** (a `throw`, a `?`, a failed read): the
  group first waits for every task, then that failure leaves, and every unread
  failure is attached to it as its `secondary`, in written order. The error the
  code chose to throw leads, because it is the one its handlers are written
  for, and the order is still the source's.

Early exit waits; it does not cancel. A task that panics cancels its siblings,
and the group throws `task::Crashed` where it ends (ADR-328 D8); a task whose
block is full fails only itself (D19). A cleanup's failure attaches as
ADR-292 D10 says.

### D22 - A failure meets the same handlers in every form, in this order.

```nika
let page = async http::get(url) catch { Page::empty() }   // the fallback
let h = async(handle) fn { crawl(site) } catch { [] }     // the fallback of a handle
let n = h.join() catch { [] }                               // a catch where it arrives
```

1. **In the task.** A `catch` inside the task's expression or lambda is the
   task's own and runs at once, when the task fails.
2. **Where the failure arrives, for a handle.** Otherwise a handle's failure
   is held; no handler runs. It arrives at the `join`, and a `catch` that
   encloses the join handles it. A value form's failure has no such place: D6
   waits before the whole statement that first names the binding and never
   splits a statement, so no `catch` inside the binding's block encloses the
   wait; its handlers are steps 1, 3 and 4 (owner, 2026-11-22, #2654: the
   earlier text gave the value form a step 2 that D6 left no case for).
3. **The fallback.** Otherwise the `catch` written directly after the `async`
   expression runs: for the value form at the wait point, its value becoming
   the value, and the statement goes on with it; for a handle inside the join,
   its value becoming the join's; for a detached handle that is never joined,
   in the task itself when the task fails, instead of the error going only to
   standard error.
4. **The receiver.** Otherwise the failure goes on: it leaves from the wait
   point or the join, or, unread, it is the group's at its end (D21); for a
   detached task nobody joins, standard error (ADR-346 D6).

A cancellation the program asks for (`h.cancel()`, the losing arm of a
`select` (`async(race)`, D44), a join's `on_timeout: task::OnTimeout::Cancel`) is not a failure: it
runs no fallback. `task::OverBudget` (D19) and a deadline's `task::TimedOut`
(D16) are failures and run it. A handle a `join` took is used up, and a later
use of it is `NK2105`; `NK2118`, which refused a mention after a `catch` had
taken a value form's failure, is retired with step 2 of the value form. The `throws`
walk: the function throws what the fallback throws, or the task's whole set
where there is no fallback.

**What it costs, named:** a name can throw - `page.len()` fails without a call
that fails being written there - and a `catch` around that mention does not
take it: the value form's failure goes to the fallback after the `async`
expression or on to the receiver, so a reader looks in two places, a handle's
in three. The precedence is fixed and the places are lexical, which is
what keeps it readable.

### D23 - An error that crosses a task's boundary records where the task was started and where the failure arrived.

Beside its raise site, such an error records a **started** site (the `async`
form) and an **arrived** site (the wait point, or the `join` for a handle), as
text the compiler writes, like the raise site, so the success path costs
nothing. A chain of pending values gives one started and arrived pair per
crossing, in order; each `secondary` error carries its own. The long form shows
`raised`, `started` and `arrived` lines. Under `NIKAIA_TRACE=1` the task's
trace and the waiting function's are stitched, with a line
`── started at <site> ──` between them, per crossing.

### Fan-out over a collection

### D24 - Fan-out over a collection is `std`'s `par_iter` chain, and its lambdas may pause.

```nika
let bright = pixels.par_iter().map fn(p) { p.brightness * 1.5 }.collect()
let pages = urls.par_iter(limit: 8).map fn(u) { http::get(u) }.collect()
```

`map`, `filter` and `for_each` take a lambda that may pause; `NK2209` is not
asked of them. The tasks a chain runs belong to the call: the call is their
group, and it returns when every one has ended (D4).

### D25 - The compiler picks the execution from the lambda's pause property.

* **A lambda that never pauses** runs in pieces on the cores, claimed while the
  work runs (Part II 12.6), at most `task::cores()` at once.
* **A lambda that may pause** runs one task per element, under admission and
  `limit:` (D18), polled by the call's group (D20).

The meaning does not depend on which: D26's rules hold for both, and the
setting of `user_parallelism` changes the duration only (for a crash nobody
took, as D47 says).

### D26 - One rule set for every element, the same as for every task.

* Results come back in input order, whatever order the elements end in.
* Every failure is kept: the first in input order is thrown where the call
  returns, the others are its `secondary` list in input order (D21).
* A full block fails only its element, with `task::OverBudget` (D19); only a
  panic cancels the other elements, and the call throws `task::Crashed`.
* `NK2104` is asked of a `par_iter` lambda against itself, as of tasks that run
  beside each other: a lambda that writes stdout or another resource is
  refused, naming it. `limit: 1` written as the literal exempts it (D15).
* `NK2107`: a lambda that changes a name bound outside it, whatever the
  chain's `limit:` (2026-11-08, #1423). `limit: 1` frees
  the lambda from meeting its own other runs (`NK2104`), as it frees the tasks
  of an `async(limit: 1)` group from meeting each other; a name a task changes
  is refused on its own there as well (D7), since the elements still run on a
  worker of the pool and not on the line that bound the name.

### D27 - `limit:` replaces `workers:`; `within:` and `admission:` are taken by the chain.

`xs.par_iter(limit: n, within: d, admission: s, piece: k)`, and `limit:` on
`fold` and `par_fold` where `workers:` stood. `limit: i64` caps how many pieces
or tasks run at once; below `1` it panics, naming the option. `within:`
cancels the call's running tasks when it runs out, and the call throws
`task::TimedOut`. `admission:` names the strategy for a pausing chain; a
computing one ignores it.

The deadline goes with the walk to the step that ends it, through `let`,
`map`, `filter` and the rest, and through a walk it is handed to: `zip` and
`chain` make a walk with the deadline of each walk they take, so the step that
ends `ys.iter().zip(xs.par_iter(within: d))` throws `task::TimedOut` rather than
hand back the pairs made in time (#1423). No other door is open: a program
cannot hand a walk to a function of its own nor take one back ([ADR-105](adr-105.md)
D4), so no step ends a walk whose deadline the checker has not seen, and a
chain without `within:` keeps no failure slot (D28).

### D28 - What the shared rules add is paid only where the compiler knows it is needed.

* A failure slot only for a lambda that can throw, and its list is allocated on
  the failure path; a lambda that cannot throw has no slot.
* A block only for a lambda that places an allocation in it (ADR-327 D13); a
  lambda that places none runs without one and cannot end with
  `task::OverBudget`. One that does runs each element as a task for its memory
  too, so the meaning does not depend on D25's choice: the element has a task's
  budget in its piece's block; what it hands back, and anything else that
  outlives it, is built outside the block (ADR-327 D9), so what it leaves there
  is freed when it ends (ADR-327 D10) and the block needs no reset between
  elements; a full block unwinds that element alone (D19), and the piece
  catches it at the element's boundary and keeps `task::OverBudget` among the
  call's failures (D26), with no failure slot in the lambda (supervisor,
  2026-11-22, with the owner, #2678: this follows from D19, D25, D26 and
  ADR-327 D9, D10, D13; the earlier text asked for a reset that cannot be
  needed).
* Every check (`NK2104`, `NK2107`, `NK2119`) is compile-time only.

Before the lowering is accepted, `par_iter().map(…).collect()` over 10^6
elements is counted against Rayon (callgrind, release builds on both sides,
LTO stated, the same output first), once with a lambda that can throw and once
with one that allocates.

### D29 - The lambdas of `fold`, `par_pieces` and `par_fold` never pause.

`init`, `step` and `merge` of `fold` and `par_fold`, and a `par_pieces`
lambda, are action code and may not pause (`NK2209`, [ADR-235](adr-235.md)).
A fold over values that need a pause is written as a pausing `map` followed by
the `fold`: `xs.par_iter().map fn(u) { http::get(u) }.fold(…)`. The help of
`NK2209` on a `fold` lambda names that chain.

**Why.** An accumulator is folded by one worker at a time without a lock
(Part II 12.6); a step that pauses would hold the accumulator across the pause,
or fold it by tasks that meet. The pausing part has a place of its own in the
chain already.

### D30 - `async` starts only tasks whose number stands in the source; no loop has a value.

*Narrowed by D49: a statement `async e` and an `async { }` may stand inside a loop's body.*

An `async` form inside a loop's body - the same function, a nested block of it
included - is refused (`NK2120`), and the help names
`xs.par_iter().for_each fn(x) { … }`. A lambda's body is a function of its own
(Part I 5.3), so a lambda written inside a loop may hold an `async` form. So a
group's tasks are counted in the source, and a group of fixed size is laid out
without an allocation. There is no `async` loop, and ADR-276 D13 holds for
every loop: no loop has a value.

### D31 - `async xs.par_iter() … .collect()` is one task that fans out, beside the code after it.

```nika
let pages = async urls.par_iter().map fn(u) { http::get(u) }.collect()
log(f"{urls.len()} requests started")
for page in pages { index(page) }      // waits for every one
```

The prefix makes the whole chain one task of the enclosing group; the chain's
own elements are the tasks of the call's group (D24).

### Tools, codes and names

### D32 - `--overlaps` reports every task and every `par_iter` execution, and a lambda that starts to pause is a warning.

`--overlaps` lists each task an `async` form starts, its window (the first and
last line), where it is waited for, its group's end and which tasks are started
first (D20); and every `par_iter` call with the execution chosen (pieces or one
task per element) and why: the call that makes the lambda pause, or none. The
name says what it reports - what runs beside what - and no keyword.

Where the committed ledger recorded a `par_iter` site as running in pieces and
its lambda can now pause, the build warns (`NK2119`) at the call that made it
pause, as `NK2211` does for a function (ADR-288 D32); committing the ledger
acknowledges it. A lambda written to pause gets no warning, because nothing
changed.

### D33 - The codes.

`NK2110` a task with nothing beside it (D7); `NK2111` an `async { }` that
starts no task (D9); `NK2112` `limit:` on a form that starts one task (D15);
`NK2115` `async` before a function's declaration (D5); `NK2118` retired (D22); `NK2119`
(warning) a `par_iter` lambda starts to pause (D32); `NK2120` `async` inside a
loop's body (D30); `NK2121` a deferred handle not started, or started twice, on
some path (D12); `NK2122` a child handle that leaves its group (D11). `NK2123`, `NK2124` and `NK2125`
were warnings on a `spawn`, an `overlap` block and a `task::scope` call (D39);
the forms are removed (#991), and the three codes are retired, not reused. `NK2109`
is asked of a `join(within:)` as D17 says. `NK2127` (warning) a task `NK2104`
skips because a call it reaches has touches nothing describes (D46). `NK2113`, `NK2114`, `NK2116` and
`NK2117` are retired and not reused.

### D34 - The names are final.

The keywords `async` and `sync` stay. The options `handle`, `deferred`,
`detached` and `on_timeout`, the type `task::ChildHandle` and `h.start()` are
final, as are `par_iter`, `Par`, `piece:` and `--overlaps`.

The word *async* names the keyword and nothing else: a text about pausing says
*pause*. Part I 8.1's heading is "Pausing Without Marking Functions"; Part II
11.1's is "Implicit Pausing and the Scheduler". Part II 12.4 keeps "Racing
Tasks": a `select` arm is a task (D1). Part II 12.7 keeps "Work That Borrows:
`async`".

## 5. Consequences

* One kind of task and one word that starts it. A reader finds every task by
  `async`; whether it outlives its group is `detached`, written where it
  starts. The forms this replaces - the `overlap` block, the scope lambda with
  its handle, the `async` loop, a cancel function beside `h.cancel()`, and,
  once the move is built, `spawn` - have no place in the language.
* The common case, a value computed beside other work, has no handle, no name
  it does not want and no method to call.
* A function's signature still says nothing about pausing; that is unchanged
  on purpose.
* A `par_iter` lambda that prints or writes another shared resource is refused
  (`NK2104`, D26); the way out is the value, printed after the call, or
  `limit: 1`.
* A task's full block is not a panic: `task::OverBudget` reaches its receiver,
  and the panic hook stays for bugs.
* **What it costs:** the window, wait and group analysis in the checker; a
  value waited for before a call or an operation, not only before a statement;
  two handle types, `ChildHandle` and `TaskHandle`, because one borrows and one
  does not; a group runtime with a limit and admission; two sites more on an
  error that crosses; a name that can throw (D22); every `spawn` in `tools/`,
  tests and examples rewritten (mechanically).
* **A silent performance cliff, named.** One call in a `par_iter` lambda that
  may pause - a log line that flushes, a cache miss that reads a file - turns a
  chain over the cores into tasks that take turns on one thread (D20).
  `NK2119` and `--overlaps` make it visible; they are not a refusal.

## 6. What this does not decide

* A pending value or a handle as a task of `async(race)` (D44).
* Cancelling the other tasks of a group at the first failure (ADR-292 §6
  stands, as an option, if it comes).
* Naming any group other than the enclosing one and the process; `detached`
  names only the process.
* Whether a pausing child task that shares something (a borrow, a plain count
  held outside it) may run on the pool; one that shares nothing may (D45).
* `order: Any` on `map` and `collect`; results keep input order (D26).
* What a full block does in `main` beyond what an uncaught error does.

## 7. Where it is specified

Part I 5.3 (a lambda after `async`), 5.4, 7.1 (started and arrived sites), 8.1,
8.1.2 (the model, the forms, the group, the check, failures, admission), 8.2,
8.3, the reserved words; Part II 11.2, Chapter 12 (the memory budget,
`task::OverBudget`, admission), 12.2, 12.4, 12.5, 12.6, 12.7; Part III 13.3b,
17.1's `std::task`, the `@detached` row, C.5, the `NK2101`-`NK2122`, `NK2203`,
`NK2209` and `NK1132` rows, and `--overlaps`.

### D35 - A task's crash is a failure only where the task can panic (owner, 2026-11-07, #1355).

*Changed by [ADR-exit-v1](adr-exit-v1.md) D7: the ledger has no `?`; every function has an answer, for `panics` and for `exits`. Not built yet.*

Whether a function can panic is inferred, as its throw set is (Part I 7.1): a
`panic`, a run-time check the build leaves in (an index, an overflow, a
division, a claim checked while the program runs), a call to a function that
can panic, and a foreign call nothing describes are panic sites; a check the
compiler proved, and so dropped, is none. The ledger records the answer per
function as `panics` (`yes`, `no`, or `?` where the walk cannot tell), and `?`
counts as `yes`: no guarantee is given that was not shown.

An `async` form whose task can panic throws `task::Crashed` where its failure
arrives (D21, D22): it is in the starting function's throw set, and a function
that does not say `throws` catches it there or is refused with `NK2605`, the
ordinary rule, `main` included. A task that cannot panic adds nothing: no
handler is asked of its caller, a `catch` that could only take `task::Crashed`
is `NK1134`, and its group keeps no failure slot (D28). A program
is not made to handle a failure that cannot happen, and one that can happen is
handled; the rule is the same as for every other failure. `task::OverBudget`
stays as D19 says.

### D36 - A crash its fallback took cancels nothing (supervisor, 2026-11-08, by D22 and D35; #1355).

*Read with D47: "the tasks after it" are the siblings still running or not yet started when the crash arrives.*

D21 says a task that panics cancels its siblings, and D22 says a fallback
written at the form stands in for the task's failure, a crash included. Where
both meet, D22 decides: a crash taken by the task's own fallback (D22, step
2) is handled where it happens, so the group goes on as if the task had ended
with the fallback's value, and no sibling is cancelled. Only a crash that no
fallback takes cancels the tasks after it and is thrown where the group ends.
Otherwise a task that cannot panic, of which D35 asks nothing, could still
fail through a crash that was already handled.

### D37 - A task that waits for a place does not stop the main line (supervisor, 2026-11-08, by D7, D15, D18 and D20; #986).

A task over its form's `limit:`, or one the strategy does not admit yet, is
queued unstarted in written order, and the main line goes on after its start
as after any other (D7). The runtime starts the next queued task when a place
frees: where tasks run in parallel, on the thread whose task just ended; at
`user_parallelism = no`, where the main line next pauses or waits, as a task
that never pauses already runs there (ADR-292 D6); a pausing child is started
at its group's next poll (D20). Where the main line reads a queued task's
value, it waits there as for any task. The strategy of D18 decides for every
group, also one that writes neither `limit:` nor `admission:`; `std`'s is
`task::Adaptive()`. `task::Load` carries `running`, `waiting`,
`descriptors_in_use` and `descriptors_allowed` (the budget left joins it with
ADR-327's blocks, #490), and `task::Decision { start }` says how many may start
until the next decision.

### D38 - A task that waits for its own children gives its place back while it waits (supervisor, 2026-11-08, by D15 and D37; #986).

"A task is under every limit around it" (D15): a task started inside another
task's body needs a place in its own form's gate and in every gate around it.
A task that holds a place and then waits for tasks it started would, under
`limit: n`, block once `n` such parents hold every place. So a task gives its
place back while it waits for its own children (at their wait point or its
group's end) and takes a place again, as a queued task does (D37), before it
goes on. "At most `n` in flight" counts the tasks that run, not the ones
waiting for their children, and no nesting of forms can block on its own
places.

### D39 - The forms this record replaces are warned with an edit before they go (owner, 2026-11-23, #990).

Before the move removes `spawn`, `overlap` and `task::scope` (#991), the
checker warns at each use, and the warning carries the edit that rewrites it
where the edit keeps the meaning; `nikaia fix` makes those edits (`--only` picks
one code). A use the edit cannot rewrite with the same meaning is warned
without an edit: the message names the form that replaces it, and the writer
rewrites it. Users migrate at their own pace and learn the new form from the
edit; the tree is migrated the same way (#990), so the tool is tested on the
repository's own programs before anyone else's.

* `NK2123` `spawn fn { … }`, or `std::task::spawn(f)`: the edit writes
  `async(detached) fn { … }` (D13). Always mechanical.
* `NK2124` an `overlap` block: where its value is bound, `let (x, y) =
  overlap { a()  b() }`, the edit writes `let (x, y) = (async a(), async b())`
  (D6); where it is a statement whose branches give nothing, `async { async a()
  async b() }` (D9). A branch that is more than one expression, or a block whose
  branches meet a binding, gets no edit.
* `NK2125` a `task::scope` call: where its body is one `for` over a list
  whose body starts one task per element and joins none, the edit writes
  `xs.par_iter().for_each fn(x) { … }` (D27), unless the task's body prints or
  writes another shared resource (`NK2104`); any other scope (handles joined,
  tasks started outside the loop) gets no edit, and the message names
  `async(handle)` (D11) and `par_iter`.

The commit of #991 that removes a form retires its code with it.

### D40 - A handle carries its task's error set, and holds the failure until it is joined, detached or dropped (supervisor, 2026-11-23, by D22 and D35; #989).

D22 step 2 says a handle's failure is held and arrives at the `join`, where an
enclosing `catch` takes it; step 3 runs the fallback inside the join, or in the
task when the handle is detached or dropped unjoined. The join can sit in
another function than the start, so the checker can only know what it throws if
the set travels with the handle: `TaskHandle[T]` and `task::ChildHandle[T]`
carry the task's error set in their type, as a function type carries its
`throws` set and a failing sequence carries its set (ADR-error-sets-1 D1). A
binding, a parameter and a return of a handle keep the set. A fallback narrows
it to what the fallback throws. The start site counts nothing of the task's
set; the `join` throws the handle's set, plus `task::Crashed` only where the
task can panic (D35) and `task::TimedOut` where it is given `within:` (D17).
The runtime holds the failure in the handle: the join hands it to the fallback
if there is one, else to the join's caller; a `detach()` or a drop of an
unjoined handle runs the fallback in the task. A `task::OverBudget` (D19) is a
failure of the task like any other and reaches a handle's fallback the same
way.

### D41 - A read of a waiter cancelled because a task before it failed throws `task::Abandoned`, which names that failure as its cause (owner, 2026-11-23; #2787).

In a diamond (D8), where `a` fails, the first mention of `a` in written order
receives `a`'s error (D22), and every other task that waits for `a` is
cancelled. A later read of such a waiter `c` on the main line throws
`task::Abandoned`: its message says that `c` did not run to its end because
`a` failed, and names `a`'s error, which it carries as its cause. It is not
`task::Crashed`: nothing panicked. It is not `a`'s error again: that error has
one receiver, so a handler for it never runs twice and nobody compensates
twice for one failure. ADR-346 D1 asks that every error of a task has a
receiver and none is dropped without a trace; `a`'s error is received once, and
`c`'s read receives its own error, which points to it. A read of `c` therefore
throws `task::Abandoned` where `c` waits for a task that can fail, and the
checker counts it at that read like any thrown error.

### D42 - `async(detached)` may stand inside a loop's body; `NK2120` counts a group's tasks only (supervisor, 2026-11-23, by D13 and D30; #990).

```nika
while let Some(conn) = listener.accept() {
    async(detached) fn { handle(conn) }   // one free task per connection
}
```

D30 counts the tasks of a group in the source, so that a group of fixed size is
laid out without an allocation and is waited for at its end. A detached task
belongs to no group of the function: its group is the process (D13), nobody in
the function waits for it, and no layout of the function holds it. The count
D30 keeps has nothing to count there, and a lambda written in the loop may
already hold an `async(detached)` (D30), so the refusal only forced a detour.
`NK2120` refuses the value form, `async { }`, `async(handle)` and
`async(deferred)` inside a loop's body, and not `async(detached)` (with or
without `deferred`): its handle is a free `TaskHandle`, bound or unbound, and
ADR-346 D2-D6 and `NK2109` hold for it as anywhere. `spawn fn { … }` in a loop
therefore gets the edit `async(detached) fn { … }` like every other `spawn`
(D39).

### D43 - A read of a task's value whose failure an earlier mention received throws `task::Abandoned`, which names that failure as its cause (supervisor, 2026-11-29, by D8 and D41; #2884).

```nika
let a = async load(n)
let b = async f(a) catch { -1 }   // b's task is the first mention of `a`
println(f"a is {a}")              // where `a` failed: task::Abandoned
```

Where `a` fails, the first mention of `a` in written order receives its error
(D8), here `b`'s task, whose fallback handles it. A later read of `a` itself, on
the main line or in another task that does not wait for it, has no value to
read. It throws `task::Abandoned`, whose message says that `a` failed and where
its error was received, and which carries that error as its cause, as the read of
a cancelled waiter does (D41). It is not `a`'s error again: that error has one
receiver, so a handler for it never runs twice and nobody compensates twice for
one failure (D41). It is not a panic: ADR-346 D1 asks that every error of a task
has a receiver and none is dropped without a trace, and a program that ends with
no word about why breaks that. A read of `a` after a mention that can receive its
failure therefore throws `task::Abandoned`, and the checker counts it at that read
like any thrown error.

### D44 - A race is a policy of `async`: `async(race)` replaces `select` (owner, 2026-12-02, by D4 and D14; #1237).

A race starts every task like `async { … }` and differs only in its group's
policy (D4), so it is written as one: `async(race) { … }`, each statement of the
block one task, as in the group. Two policies are kept; the default needs no word:

* `async(race) { … }`: the first task that ends wins, whether it gives a value or
  fails. Its failure is the block's failure and leaves from it like any failure
  that arrives (D22); the others are cancelled.
* `async(race: task::Race::FirstOk) { … }`: the first task that gives a value
  wins; a failure of the others waits. Only where every task fails does the block
  fail, with all the failures together as one error, `task::AllFailed`, which
  keeps each in the order the tasks are written. The policy is a qualified `std`
  value like `task::OnTimeout::Cancel`, not a bare word.

The losers are cancelled through their group, as a block's end cancels what is
left of it; that is not a failure (D22) and runs no fallback. There is no
`cancel_on:`: only a handle cancels a task (D14), and a race's policy is the one
place the block says when its others stop.

The block has a value only where every task gives the same type:

```nika
let x = async(race) {
	fetch_a()
	fetch_b()
}
```

Where the types differ the block gives nothing and each statement works for
itself, as in `async { … }`; each task is a statement of its own line (Part I 3.1):

```nika
async(race) {
	x = fetch_a()
	time::sleep(1000.millis())
}
```

`within:` and `limit:` keep their meaning on it (D15, D16).

`select` goes the way of `spawn`, `overlap` and `task::scope` (D39): the checker
warns at each `select` with the edit that writes `async(race) { … }` where its
arms are calls whose value the block gives or drops, and without an edit where an
arm binds its value for a body of its own; `nikaia fix` makes the edits. The move
that removes `select` retires the warning's code with it. Until `async(race)` is
built, Part II 12.4 counts an arm that fails as an arm that ended first, the
default policy here, so a program written today keeps its meaning across the
change. (Built in #1237: `NK2126` is the warning.)

### D45 - A pausing task that shares nothing is polled on the pool as a whole (owner, 2026-12-03 and 2026-12-06, by D20 and ADR-328 D10; #1232).

*Narrows [ADR-328](adr-328.md) D10 to tasks that share something; replaces the
fourth sentence of §6. Its "the duration and not the meaning" is narrowed by
D47: after a crash nobody took, what the siblings did by then is not fixed.*

A pausing task started by `async` that **shares nothing** and is not small (D20's
size rule: no loop, no recursion and no call that is not inlined) is polled on the
pool as a whole instead of on its group's thread, always: also when it only
waits, and also when it may fail. *Shares nothing* is two
facts, both proved by the checker for each `async` task:

1. the task borrows nothing; and
2. it holds no plain-counted value (ADR-037 D7) of which a holder stays outside
   the task. A value taken along whole, or one whose count is atomic, is fine.

The compiler decides this when it compiles; nothing moves by a clock at run time.
A task that shares anything stays on its group's thread, as ADR-328 D10 says, and
pays nothing. Code outside an `async` task is never moved: `async` decides *that*
work runs beside what follows; the compiler decides only *where*, which changes
the duration and not the meaning (D20). The tasks of one group that stay on its
thread may still share plain-counted values among themselves; that is exactly
what keeps a task from moving.

**Always, not by a guess (owner, 2026-12-06).** The compiler does not try to
tell a task that only waits from one that computes between its pauses. It could
see that a task only waits (no loop, no recursion and no working call between
two pauses), but not how long a mixed task computes, which mostly depends on
data known at run time; measuring at run time is the clock this decision
rejects. Staying gains nothing measurable, and moving can only help, so every
such task moves (measured in #1232 at 30832f231, wall time natively on four
cores, instructions with callgrind, in place against moved):

* four tasks that sleep 5 ms, compute a checksum of 2M steps and sleep 5 ms:
  47.0 ms against 22.1 ms;
* the same without the checksum: 13.0 ms against 13.2 ms, 557k against 632k
  instructions;
* three tasks that sleep 50 ms: 53.4 ms against 53.4 ms, 547k against 622k
  instructions.

A move costs about 19,000 instructions, some 10 µs, per task. A task that only
waits gains nothing by moving, but it loses nothing either. A task that stays
in place and has woken waits until the line it shares a thread with pauses.

**Why it is sound.** ADR-328 D10 keeps a pausing task in its group for two
reasons; neither holds for such a task.

* *Outliving a borrow.* By 1 the task has nothing to outlive; the group still
  waits for it (D1), so its end and its failure go to the group's receiver as
  before (D3).
* *A plain count on two threads.* A plain count is sound as long as every change
  to it happens on one thread at a time, ordered by happens-before. Let *v* be a
  plain-counted value the task holds. By 2, every holder of *v* is inside the
  task's future. The future is handed over as one value: the group's thread
  writes it before the hand-over and never reads it again; the pool worker that
  polls it acquires it through the hand-over's token (the `moved-task` crate,
  ADR-218); a later poll on another worker acquires it through the same token,
  released by the poll before. So at every moment exactly one thread can reach
  any holder of *v*, and each change to *v*'s count happens-after the one before.
  The count needs no atomic. Rust's `Send` cannot see this, since it judges `Rc`
  by its type and not by where its holders are; the crate licenses the move on the
  checker's proof, as `joined-borrow` licenses D8.

**What would break the proof**, and so must make the checker keep the task on its
group's thread:

* a holder of *v* left behind on the group's thread, in the main line or in a
  sibling, including one created by a `keep`;
* *v*, or a value holding it, reached through a lock, a `dyn` value or a container
  the task does not own whole;
* a holder stored in a global or a thread-local the task does not own;
* a value the runtime hands to the task that holds a plain count of the group's
  (a waker, a group handle): these are atomic or stay outside the moved future.
* a group the task's body starts with an `async` of its own (#3389): its tasks
  take places in the gates around the task (D15) and give them back while it
  waits for them (D38), through the task's frame, which the group's thread
  holds and sets as the current one where it polls the task. Such a task stays;
  its own tasks that share nothing move. A failure needs no exception: a `?`
  or a `return` in the body ends the moved future with the task's own error or
  value, which the group receives where the body would have left;
* a sibling's handle the body joins: it is a local of the group's, so such a
  task stays;
* a group a callee of the task starts (#3395): not seen at the task's site,
  so the moved task carries its frame of gates (D15) and sets it as the
  current one on whichever worker polls it; the callee's tasks take their
  places in those gates there. A gate a task under it moves with counts
  atomically (D18), so its places are taken and given back from any thread,
  and a place found free is taken in the same step, under the gate's lock;
  a frame that holds a plain gate - its group moved none of its own tasks -
  never leaves its thread, so a task started under it stays as well;
* cleanups the task parks (ADR-297 D3) in a queue of the thread that polls it:
  the moved future settles them itself, inside, at its end, so they go with it.

**How it is tested.** The hand-over is modelled with Loom in every interleaving
(the group's thread, two workers, a waker; owner's condition, met in
`crates/unsafe/moved-task`). In test builds a plain count records the *run* that
owns it (the group's thread's run, or one moved task) and checks it on every
change; the values a moved task takes along are re-marked as the moved task's at
the hand-over, so a holder the checker missed fails at its next use without a race
having to happen. The guard is off in a normal build and in every callgrind count.

**Rejected:** moving after a measured overrun at run time (a clock read per
resume, an atomic group queue, atomic counts for every task that *could* move);
moving every pausing task (it takes free borrowing away); splitting a task into
segments between pauses (more machinery for the same gain). A written form for a
value needed in the next statement (`async(pool) e`) was rejected too (owner,
2026-12-03): `NK2110` stands until a measured counter-example shows a program
today's forms cannot write.

### D46 - A pause touches no data; pausing is read from the missing `sync`, never from `touches` (owner, 2026-12-05, by D7; #3146).

*Narrows D7's "a task the compiler cannot account for is not refused" for a
task that waits.*

`time::sleep` and `task::yield` carry `touches = []` in `std.contracts`. A wait
is a scheduling point, not an access to data: Rust's borrow checker, Swift's
`Sendable` checks and Go's race detector all check data and ignore sleeps. So a
task that sleeps is checked against its window and its siblings like any other
(`NK2104`); before, the missing `touches` made every caller of a wait
unaccounted for, and D7 left nearly every real task unchecked.

That a call pauses is a fact of its own, its missing `sync` line (ADR-288), and
**every rule that orders by pausing reads that line, never `touches`**:
ADR-379's reorder moves only statements that call nothing, and a rule that
reorders by touch sets alone has to ask `sync` first. A new touch kind for
time ("the clock") was rejected: two tasks that both sleep would conflict, a
false refusal, for nothing a rule needs.

Where `NK2104` still skips a task because a call in it, or in a statement of
its window, has touches nothing describes, the checker says so: `NK2127`
(**warning**) at the task, naming the call. A program is not refused for it
(Part III C.4); the warning is what makes README's "the report says so" true.

### D47 - "The duration, not the meaning" holds for every end the program reads; after a crash nobody took, what the siblings did by then is not fixed (owner, 2026-12-05, by D20, D21, D36 and D45).

*Narrows D20's, D25's and D45's "changes the duration, not the meaning", and
says which siblings D21 and D36 cancel.*

D7 and D8 show that the tasks of a group meet on no data, and D45 that a plain
count a moved task holds needs no atomic. Neither says anything about a crash,
and a crash is where the setting shows: whether a sibling has ended, how far it
got and what it did on the way depend on when the crash arrives, and that
depends on the threads and on when I/O is ready. A pausing task that crashes
before its first pause shows it plainly: polled by its group, it crashes at its
first poll and a sibling written after it has not run; moved to the pool by D45,
the sibling races the crash.

```nika
async {
    a()   // pauses, shares nothing, crashes at once
    b()   // pauses, writes a file, then pauses
}
```

So the claim is stated for what it covers. **Every end the program reads - a
value, a failure, a crash a fallback takes (D36) - is the same at every setting
and every placement; only the duration differs.** For a crash that no fallback
takes:

* **Fixed:** the group ends with `task::Crashed`, which leads, as D21 says; no
  task outlives the group (D1); every sibling has ended, been cancelled or was
  never started when the group's end is passed; cleanups run as for any
  cancellation.
* **Not fixed:** which siblings ended before the crash arrived and which are
  cancelled, what a cancelled sibling did before it was cancelled (its writes,
  its output), and so which of the siblings' failures travel as `secondary`.
  The siblings D21 and D36 cancel are those still running or not yet started
  when the crash arrives: a pausing one is dropped at its pause, a queued one is
  not started (ADR-328 D10), one that never pauses runs to its end.

A crash is a defect, not control flow: a program that depends on what its
siblings did before a crash nobody took depends on timing, and did so before
D45 already - a task that never pauses crashes on the pool beside its siblings
(D20), and a pausing sibling's progress follows when its I/O is ready. Where
the program needs a defined state after a crash, it takes the crash where it
happens, with the task's fallback (D22, D36), or restarts by a supervisor's
policy (Part II 12.8).

**Rejected:** keeping a task that can panic (D35) on its group's thread, so
that D45 adds no case: it takes D45's gain from nearly every real task, and the
crash of a task that never pauses or a sibling's I/O keeps the outcome a matter
of timing all the same; ordering a crash after the siblings written before it
(they run to their end first): it makes a crash wait for work that only delays
the failure, and fixes nothing for the siblings after it.

### D48 - A race over a collection is `par_iter(race:)`; a race has no upper count (owner, 2026-12-08, by D24, D30 and D44; #3505).

*Extends D44 to a collection; lifts the count of eight Part II 12.4 named.*

D30 counts a group's tasks in the source, so `async(race) { … }` races only the
statements written in it. A race over a collection whose length is known only
at run time - the first mirror that answers, the first of several resolvers -
is fan-out over a collection, which D24 gives to the `par_iter` chain alone. So
the race is an option of that chain, as `limit:` and `within:` are:
`xs.par_iter(limit: n, race: task::Race::FirstOk)`. It takes the same
`task::Race` as `async(race:)`, with the same meanings:

* Each element is one task (D25), whether its lambda pauses or not; `limit:`
  still bounds how many run at once, so later elements start as earlier ones
  end, and an element not yet started when the race is decided never starts.
* A walk made with `race:` ends in `map` or `for_each`, directly after
  `par_iter`. `map` ends it with the winner's value, `for_each` with nothing.
  Any other step on it (`filter`, `collect`, `fold`, `zip`, `chain`) is refused
  (`NK2130`): a race keeps one end, so a step that combines several has
  nothing to combine.
* The losers are cancelled through the call's group, as in D44; it is not a
  failure and runs no fallback. Under `FirstOk` a failure waits; only where
  every element fails does the walk throw `task::AllFailed`, with the failures
  in the order of the elements.
* Over no elements nothing can win: the walk throws `task::AllFailed` holding
  no failure, under either policy. An empty race is "every task failed",
  vacuously, and a caller that handles `AllFailed` handles it.

D44's race had at most eight tasks. That count came from the vehicles `std`
once wrote for each number of arms, not from a rule; a race needs at least two
tasks, and the compiler lays out a group of any fixed count (D30).

**Rejected:** `async(race) for x in xs { … }`, which brings back the `async`
loop D30 removed and a group whose count is not in the source; collecting
handles and a `task::first(handles)`, which needs a handle form in a loop
(`NK2120`) and a second decision on what `first` cancels; a terminal `.race`
after the walk, which says the same with one more step and separates the
policy from the options that shape the same tasks (`limit:`, `within:`);
an empty race that gives `None`, which makes every race's value an `Option`
for a case that is a failure of the input; no form at all, which leaves a
common case to a hand-written loop of handles and cancels.

### D49 - A statement `async e` may stand inside a loop's body and joins the group around the loop; the loop pauses where the group's queue is full (owner, 2026-12-08, by D9, D18, D37 and D42).

*Narrows D30: its refusal keeps the value form and the handle forms, not the statement. Changes D9's group for a statement inside a loop.*

```nika
async {
    for path in paths {
        let text = fs::read(path)       // the loop's own work, on the main line
        async index::add(path, text)    // one task per element, beside the loop
        log(f"queued {path}")
    }
}                                       // every task has ended here
```

D30 counts a group's tasks in the source so that a group of fixed size is laid
out without an allocation. That is the compiler's reason, not the programmer's:
a statement `async e` names work that runs beside what follows and is waited for
at its group's end (D9), and inside a loop it means the same, once per pass.
D42 already lets `async(detached)` stand in a loop because its refusal only
forced a detour; the same holds for the statement. So:

* **The statement is allowed.** A statement `async e` (D9) inside a loop's body
  starts one task per pass. Its group is the innermost `async { }` around the
  loop in the same function; where none encloses it, the block that holds the
  outermost loop around the form. It is never the loop's body: a group per pass
  would wait at the end of each pass and run nothing beside the next one.
* **An `async { }` inside a loop's body is a group per pass**, of the fixed size
  its statements count, and it is allowed: it is waited for at the end of its
  pass, as anywhere.
* **What stays refused (`NK2120`):** the value form `async e` inside a loop's
  body, `async(handle)` and `async(deferred)`, as D30 and D42 say. Values over a
  collection are the `par_iter` chain's (D24, D31, D48): no loop has a value
  (ADR-276 D13). The help names `xs.par_iter()` for them, as before.
* **The group grows.** A group that a loop adds to is laid out as a group of
  run-time size; the allocation is paid only by a group with a statement `async`
  inside a loop (D28). A group whose tasks are counted in the source is laid out
  as before.
* **The queue is bounded, and the loop pauses where it is full.** A task the
  strategy does not admit yet waits unstarted (D37). A group a loop adds to holds
  at most as many unstarted tasks as its form may run at once: `limit: n` where
  the form writes it, else the strategy's current stage (D51). Where the queue is full,
  the loop pauses at the `async` until a task of the group ends and the next
  queued one starts. Memory for waiting tasks is so bounded by twice what runs.
* **A pause does not idle the thread.** While the loop pauses, its thread polls
  the group's tasks, as a group's end does (D20); where the tasks run on the pool
  (D45), the thread waits only for the first of them to end. The loop's other
  statements - preparing the next element, cleaning up after the last - run on
  the main line between its `async` forms, in order, as everywhere (D9); they
  stop only while the queue is full, which is when starting more would only add
  waiting work.

**Rejected:** an unbounded queue, which lets a loop over a large collection make
every task before the first ends and fails at the memory D18 protects; a loop
that never pauses and drops or fails a task over the bound, which loses work
the program wrote; a group per pass, which runs nothing beside the next pass;
keeping D30's refusal, which leaves a common case to a lambda or a `par_iter`
written only to get around the counting.

### D50 - `std`'s strategy keeps a window of tasks started and not yet ended, which only ended tasks open (owner, 2026-12-08, by D18, D37 and ADR-net-serve-v1 D9).

> **Replaced by D51 (owner, 2026-12-09, #3517):** a paused task holds its place in the window, so a form can hang at one worker. The text below keeps the decision as it stood.

*Extends D18 and D37's `task::Adaptive()`; extends `task::Load`.*

D18 refused a default number: a count fits tasks of one weight and speed only.
A form with no `limit:` still needs a bound beside memory and descriptors: ten
thousand tasks of which none has ended yet say that starting more only adds
waiting work. What says how many are worth running is what the run shows - how
fast tasks end and how long one takes - and only tasks that end show it. So
`task::Adaptive()` bounds a form by a **window**, the tasks of the form started
and not yet ended:

1. **It starts at `task::cores()`.** Fewer leaves a core without work where the
   tasks compute. It is where the window starts, not the bound D18 refused: the
   window leaves it as soon as tasks end.
2. **Only an ended task opens it.** Each task that ends lets two start, its own
   place and one more, so the window doubles each time as many tasks end as it
   holds, and it grows exactly as fast as tasks end. A form none of whose tasks
   ends does not grow past its start.
3. **It stops where more running tasks end no more of them.** The tasks in
   flight are the rate at which they end times how long one takes (Little's
   law). Tasks beyond that rate times the shortest time a task took do not raise
   the rate; they only wait. The window is held at no more than **twice** that
   product: `2 × rate × shortest`, both read over the tasks that ended since the
   last decision. While tasks only add to the rate, a task's time stays near the
   shortest, the product follows the window and twice it leaves room to grow by
   rule 2; once the work is saturated - the cores busy, the far side slower - the
   rate stays, the times grow, and the window stays at twice the point where
   adding stopped helping. The factor two is the step by which rule 2 probes for
   more, and it keeps a task ready where ends come in bunches. Where the rate
   falls, the window falls with it, never below its start.
4. **Memory and descriptors still bound it** as D18 says, and the runtime's
   ceilings stand (ADR-net-serve-v1 D10). `limit: n` caps it on top.

The window is also the bound of D49's queue: a loop pauses where as many tasks
wait unstarted as the window holds.

`task::Load` gains what rule 3 reads, counted by the runtime for the form since
the last decision (ADR-net-serve-v1 D9's `Load` grows and never shrinks): `ended`, the
tasks that ended; `elapsed`, the time since the last decision; and `shortest`,
the shortest time from start to end among the tasks that ended. A task's start
and end each read the clock once. A form whose `admission:` names its own
strategy is shown the same `Load`.

The clock here decides *when* a task starts, which D18 gives the strategy; it
never decides *where* code runs, which is what D45 refuses to measure, and it
changes no meaning (D20). The strategy is written in Nikaia; the runtime counts
and reads the clock (ADR-platform-layer-v1).

**Rejected:** a default number such as ten thousand, which D18 refused for the
same reason: too many for tasks that each hold much, too few for tasks that each
take a moment; growth by the clock alone (so many more per beat), which grows
while nothing ends; a target duration in seconds, which has no value that fits
every kind of task; telling computing from waiting tasks and choosing for each,
which the window finds without knowing; starting at one task, which leaves the
cores idle for as many rounds as the window takes to reach them.

### D51 - `std`'s strategy delays starts and never withholds them: a stage of starts sized from the headroom, doubled while tasks show their cost, halved under pressure, never below one start per beat (owner, 2026-12-09, by D18, D37 and ADR-net-serve-v1 D9; #3517).

*Replaces D50. Extends D18 and D37's `task::Adaptive()`; extends `task::Load`.*

D50's window counted the tasks started and not yet ended. A task that pauses
holds its place there, so a form whose task waits for a later sibling, or for
work the window keeps from starting, waits forever; at one worker the second
task never starts (#3517). A strategy may therefore bound **when** a task
starts, never **whether** it does: what it counts is starts, and a paused task
holds no place. CPU is bounded by the pool's workers already (D20, D45); what
the strategy guards is the memory and the descriptors that tasks hold. So
`task::Adaptive()` admits a form's tasks in **stages**:

1. **The headroom, `M`.** The number of tasks of the form that memory and
   descriptors carry before they get tight is the smaller of
   - half the descriptors still allowed (`descriptors_allowed -
     descriptors_in_use`), divided by the descriptors one task holds, and
   - half the free memory (`memory_reported - memory_held`), divided by the
     bytes one task holds.

   What one task holds is read from the run: `descriptors_in_use` and
   `memory_held` divided by `running`; before a task of the form runs, one
   descriptor and one segment (64 KiB, ADR-327 D15). A measure the system does
   not give (`descriptors_allowed` or `memory_reported` zero) drops out; where
   both drop out, `M` is unbounded. `M` is at least one.
2. **The first stage is `M / 16` starts at once**, at least `task::cores()`
   and at most `M`. They start without pacing: while the headroom is ample
   nothing is braked. For `M = 4096` that is 256.
3. **The next stage doubles**, capped at `M`, when all three hold:
   - **demand**: the stage's starts are used up and tasks still wait;
   - **cost seen**: every task of the stage has reached its first halt - its
     first pause or its end - so what it holds is counted in `Load`;
   - **room**: the occupancy is below one half.

   Where the second does not hold one beat `T` after the stage opened, it is
   waived: a task that computes long without pausing does not hold the form
   back. `M = 4096` reaches 4096 after four doublings. A stage at `M` is
   followed by another of `M` on the same three conditions.
4. **Pressure halves it.** The occupancy is the larger of `descriptors_in_use
   / descriptors_allowed` and `memory_held / memory_reported`. Above three
   quarters the next stage is half the last; above one half it does not grow.
   No stage starts more than `M`.
5. **The floor is one start per beat.** While a task of the form waits, at
   least one starts every `T`, whatever rules 3 and 4 say. A waiting task so
   starts after at most its place in the queue times `T`, beyond the runtime's
   ceilings. `T` is 10 ms, a field of `task::Adaptive` that a program's own
   strategy may set otherwise.

   *Addendum (supervisor, 2026-12-13, #3710):* **the runtime learns when to
   ask again from the decision.** `task::Decision` gains `again: Duration?`,
   left out as `null`. Where a decision starts none and sets it, the runtime
   asks the strategy again once that time has passed since this ask, or
   earlier where a task of the form ends; it arms the clock for it and does
   not poll the waiting task in between. Where it is `null`, the strategy is
   asked again at the next round, as before. `task::Adaptive` sets it to what
   is left of its beat (at most `T`), so a strategy that starts nothing does
   not keep the runtime busy reading the system's measures every round.

`limit: n` caps it on top. The ceilings the runtime keeps whatever a strategy
says - D18's block budget, ADR-net-serve-v1 D10's descriptor ceiling, a written `limit:`
- are not this decision's and can still hold a task back; where they can hang a
program is #3527's.

**Why it cannot deadlock.** The strategy only delays: by rule 5 every waiting
task starts within a bounded time, and a paused task takes no start from
another. A task that waits for a sibling not yet started therefore waits at
most until the floor reaches that sibling; at one worker the paused task gives
the thread up and the started one runs (D20). Nothing the strategy decides is a
wait on another task, so it adds no cycle to the ones D8 and D20 rule out.

D49's queue is bounded by the current stage: a loop holds at most as many
unstarted tasks as the stage allows, at least `task::cores()`, and pauses at
the `async` where the queue is full.

`task::Load` gains, counted by the runtime for the form since the last decision
(ADR-net-serve-v1 D9's `Load` grows and never shrinks): `started`, the tasks that
started, and `halted_first`, the tasks that reached their first pause or their
end. D50's `ended`, `elapsed` and `shortest` stay; `Adaptive` reads `elapsed`
for its beat and not `shortest`. The strategy is written in Nikaia and keeps
its stage, the starts left in it and the time since it opened in its own
fields; the runtime counts and reads the clock (ADR-platform-layer-v1). The
clock decides when a task starts, never where code runs (D45), and changes no
meaning (D20).

**Rejected:** D50's window of tasks started and not ended, which a paused task
holds and which hangs a form at one worker (#3517); a plain slow start from one
or from the cores, which takes many rounds to reach headroom that was there at
the start; no strategy beyond memory and descriptors, which lets ten thousand
tasks start before the first shows what it holds; a threshold that withholds a
start outright, which turns a brake into a hang; a default number, which D18
refused.
