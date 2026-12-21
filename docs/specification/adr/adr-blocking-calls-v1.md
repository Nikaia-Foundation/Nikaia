# ADR-blocking-calls-v1: A Call That Blocks Its Thread Stays a Direct Call; While It Blocks, a Stand-in Thread Runs the Thread's Other Tasks, and Only a Target Without Threads Makes the Call Pause

**Status:** Accepted
**Date:** December 20, 2026 (owner, decided with the supervisor on [#4381](https://github.com/Nikaia-Foundation/Nikaia/issues/4381))
**Answers:** [#4381](https://github.com/Nikaia-Foundation/Nikaia/issues/4381) - whether `fs::metadata`, `fs::exists`, `fs::read_dir` and the other file calls the contract promises `sync` stay `sync` when a target can only reach files through a host that answers later (`wasm32-unknown` over OPFS), and what a slow blocking call (a network file system, a C library) does to the other tasks of its thread.
**Supersedes / Related:**
[ADR-288](adr-288.md) (`sync` as a written promise and as an inference; D28 the promise across packages);
[ADR-threads-v3](adr-threads-v3.md) (the pool; `Local` and `Crossing` decided by what crosses a thread, never by how many threads run);
[ADR-401](adr-401.md) D3 (an id names a thread, not a task: a task may change thread at a pause point);
[ADR-284](adr-284.md) D24, D36 (`wasm32-unknown`, a pausing export is a Promise);
[ADR-263](adr-263.md) D1 (the runtime configuration);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (the platform calls of D1 and D4 are Rust primitives without decisions)

## 1. Question

The contract promises `sync = true` for nine file calls: `fs::exists`,
`fs::metadata`, `fs::read_dir`, `fs::create_dir`, `fs::remove`, `fs::rename`,
`fs::copy`, `fs::copy_between` and `fs::free_space`. On Linux, Windows and
macOS each is a system call that blocks its thread and returns. On
`wasm32-unknown` the files are the browser's OPFS, whose directory and metadata
calls exist only as Promises: the call cannot block, it can only pause.

Two questions follow. Is `sync` a fact about the function or about the function
on a target? And on the native targets, what happens to the other tasks of a
thread while one of its calls blocks for long, on a network file system or in a
C library? Pausing is implicit (Part II 11.1), so a call that starts to pause
changes no caller's text; what it changes is where it may stand: in a `sync`
function, a door, a `par_iter` lambda.

## 2. How others do it

* **Go** marks a goroutine that enters a system call, and a monitor thread
  (`sysmon`) hands the processor's run queue to another thread when the call
  takes longer than about 20 µs. A goroutine moves freely between threads, so
  the handover needs nothing from the program.
* **Node** offers each file call twice, `fs.statSync` and `fs.promises.stat`;
  the program chooses, and a blocking call stops the event loop.
* **Tokio** runs a blocking call on a thread of its own pool
  (`spawn_blocking`) and awaits it; every file call goes through it.
* **Rust's standard library** blocks the thread and leaves the rest to the
  program.

## 3. Options, weighed

| Option | What it does | Why it lost |
| :--- | :--- | :--- |
| Every file call pauses, on every target | the call goes to an I/O worker and the task waits | a metadata call from the page cache costs a system call; through a worker it costs two thread handoffs on top, the common case pays for the rare one, and every file call leaves `sync` code for good |
| Two functions per call, as Node | `fs::metadata` and a pausing twin | the program chooses what the runtime can see better; the surface doubles, and a library picks one for all its callers |
| Try the call without blocking first | `RWF_NOWAIT`, `RESOLVE_CACHED`, overlapped I/O on Windows; pause only when the kernel would block | there is no such form for `stat` and `readdir` on Linux, none at all on macOS, and a different one per platform |
| A heuristic per directory root | a root measured slow makes its calls pause | the measure needs a clock read around every call; a root changes under the program (a mount, a cache drop) |
| Tasks move between threads, as Go | the stuck thread's tasks go to the pool | a task is not `Send`: it may hold `Local` values (ADR-threads-v3), and making every task movable would make those values `Crossing`, atomic, at every number of workers |
| **A stand-in runs the stuck thread's queue (chosen)** | the call stays a direct system call; another thread works on the blocked thread's other tasks while it blocks, one thread at a time | - |

## 4. Decision

### D1 - A blocking call stays direct; while it blocks, a stand-in runs its thread's queue

A call that blocks its thread - a file call the contract promises `sync`, a
call into C (Part III 15.1) - is made directly, on the calling thread. The
thread marks itself as blocked before the call and clears the mark after it.

When the thread stays blocked past a threshold and its queue holds a task that
is ready, the runtime gives the queue to a **stand-in**: a thread of its own,
started or woken for this, that runs the queue's ready tasks as the thread
would. When the call returns, the thread takes its queue back at the stand-in's
next pause point and goes on with the task that made the call. The stand-in
goes idle.

**At any moment at most one thread runs the tasks of a queue.** A thread inside
a blocking call runs none, and a queue changes thread only where its running
task pauses or enters a blocking call. That is what makes the stand-in safe
without moving anything: the values the queue's tasks share stay `Local`, the
stand-in reaches them after the handover and never beside the thread, and the
handover itself is the one synchronisation they need.

**The queue is every task the thread would run next**, also the members of a
group that the line which started them keeps waiting (Part II 12.7): their
values may be borrowed from that line's frame, and while the line is inside
the blocking call the frame lives and nothing on the thread touches it. The
stand-in polls them under the same rule, one thread at a time, and the
handover is their synchronisation as it is the queue's.

**A thread with a door open is not stood in for** (Part II 12.2). A door's
body is `sync`, and a call into C is `sync` too, so one may run with a lock
held; a stand-in that ran a task which opens the same door would wait for the
blocked thread, while the thread, back from its call, waited for the stand-in.
Below an open door the thread simply blocks, as it does without a stand-in.

The threshold is the runtime's, not the language's, and is not part of the
specification; Go's 20 µs is the starting value. Nothing is measured on the
fast path: the thread writes its mark, and a monitor thread looks only while
some queue has a ready task and its thread is marked. The tasks of a stepper
(Part II 12.7) run only inside `s.tick()` and are never run by a stand-in.

*Why not more:* tasks that move between threads were weighed and lost (section
3). A stand-in moves the queue instead, and only at the points where its tasks
already give up the thread.

### D2 - A C library that is bound to its thread says so

Some C libraries keep state per thread and answer only on the thread that
started them (OpenGL contexts, many UI toolkits). A block of them says so:

```nika
extern(library: "GL", thread_bound: true) {
    fn glFlush()
}
```

A task that has called a function of such a block runs on that thread for the
rest of its life: a stand-in never runs it, and while its thread is blocked,
the task waits. The queue's other tasks are stood in for as before. A block
without the argument is not bound, and a function whose library is bound and
not declared so is the program's error, as every claim an `extern` block makes
is (Part III 15.1).

### D3 - A task may change thread at a pause point

Already decided by [ADR-401](adr-401.md) D3 and specified in Part I 6.10: an
id read before a pause may differ from one read after it. D1 is one more way
for that to happen; nothing changes in the language.

### D4 - `sync` is a fact per target: a call that cannot block where its target has no threads pauses there

On `wasm32-unknown` the program has one thread and the host answers file calls
later. There a stand-in cannot exist, and a blocking call would stop the page.
So the nine file calls **pause** on that target, as `fs::read` does on every
target. The contract records it per entry: `sync = true` stays, and
`pauses-on = ["wasm32-unknown"]` names the targets on which the promise does
not hold. A caller is checked against the target it is built for; an inferred
`sync` follows, since a ledger is the ledger of one build.

### D5 - Targets have levels

A target may have levels, as `x86-64` has `-v2` and `-v3`: the base target and
a level that assumes more of the host. `wasm32-unknown-v2` is `wasm32-unknown`
on a host with JavaScript Promise Integration (JSPI), which can suspend the
whole program on a Promise; there a file call blocks the program (not the
page) as it blocks a thread natively, and the nine calls are `sync` again. A
level is named in `pauses-on` like a target.

### D6 - A call that pauses only on this target, in a place that may not pause, is `NK2202` with a hint

No new code. `NK2202` refuses it as it refuses any call that can pause in a
`sync` body, a door or a `par_iter` lambda. Where the callee pauses only
because of the target, the message says so and the help names the two ways
out: call it before the part that may not pause and hand the result in, or
build for a level on which it does not pause (`wasm32-unknown-v2`).

```text
error[NK2202]: `bytes_of` is `sync`, and `fs::metadata` can pause on `wasm32-unknown`
  help: call `fs::metadata` before the `sync` part and hand its result in
  help: or build for `wasm32-unknown-v2`, where it does not pause
```

## 5. Consequences

* The file calls keep their `sync` promise on every threaded target; programs
  and libraries that call them in `sync` code keep building natively.
* A slow network file system or a slow C call holds up only the task that made
  it.
* The runtime's per-thread state (the ready queue, the current task, the timer
  of the queue) moves into the queue, so that a stand-in finds it there; what
  stays per thread is what belongs to the thread (its id, its blocked mark,
  its door depth).
* A library built for `wasm32-unknown` that promises `sync` over a file call is
  refused there, with the hint of D6.
* At `user-pool = 1` a stand-in may start a thread; still only one thread runs
  the program's tasks at a time.

## 6. What this does not decide

* `fs::open` and streamed file access on `wasm32-unknown`, `env`, `process` and
  `net` there.
* Which further levels a target has beyond `wasm32-unknown-v2`.
* How a slow blocking call is shown to the program's author (a `task-view`
  record, a measure): open.

## 7. Where it is specified

* Part II 11.1 (the stand-in), 12.1 (unchanged: a `sync` function is never
  moved mid-execution, and the stand-in moves the queue, not it).
* Part III 13.5 (`pauses-on`), 15.1 (`thread_bound`), 17.2 (the file calls
  pause on `wasm32-unknown`; target levels), the code table (`NK2202`).
* Part I 6.10 (D3, unchanged).
