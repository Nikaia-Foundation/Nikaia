# ADR-tasks-view-v1: A Program Built with `task-view` Shows Its Running Tasks, Where Each Waits and Why, on a Signal from Outside

**Status:** Accepted
**Date:** December 13, 2026 (owner, decided with the supervisor on [#3513](https://github.com/Nikaia-Foundation/Nikaia/issues/3513))
**Answers:** [#3513](https://github.com/Nikaia-Foundation/Nikaia/issues/3513) - how one finds out where a running program hangs. The dump on a signal is decided here; the live connection (a stream of task events a tool reads while the program runs) is left to a later decision.
**Supersedes / Related:**
[ADR-async-v7](adr-async-v7.md) (every task is started in a block and joined there, so tasks form a tree);
[ADR-wait-order-v1](adr-wait-order-v1.md) (waits between tasks cannot form a cycle);
[ADR-external-waits-v1](adr-external-waits-v1.md) (a wait on the outside world can carry a deadline);
[ADR-termination-v1](adr-termination-v1.md) (loops are asked whether they end);
[ADR-steps-v1](adr-steps-v1.md) (the executor's steps);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (the signal handler is a platform call)

## 1. Question

The compiler refuses waits between tasks that could never end
(ADR-wait-order-v1), asks every loop whether it ends (ADR-termination-v1), and
a wait on the outside world can carry a deadline (ADR-external-waits-v1). A
program can still stand still in a way its author did not expect: a server
waits on a peer with no deadline written, a task waits on a channel whose
sender is slow, a loop the prover could not settle runs on. Then the operator
wants to ask the running program, from outside: which tasks are there, and
where is each one waiting, on what, since when.

The owner's terms: the view can be had with tools from outside the program,
and it sits behind a compiler option, so a program built without it carries
nothing for it.

## 2. How others do it

From memory, not checked.

| Language | What it shows | How it is asked | Cost when not asked | Source |
| :--- | :--- | :--- | :--- | :--- |
| Erlang / Elixir | Every process: its current function, message queue, links, `$ancestors`; a crash dump of all processes | `process_info`, a remote shell (`remsh`), `observer`; `erl_crash.dump` on a fatal stop | Always on; the VM keeps it anyway | Erlang/OTP documentation, from memory |
| Go | Every goroutine's stack, its wait reason (`chan receive`, `IO wait`, `select`) and how many minutes it has waited | `SIGQUIT` (the program then exits), `net/http/pprof` goroutine profile | Always on | Go runtime documentation, from memory |
| Java | Every thread's stack and lock; since JDK 21 virtual threads, grouped by the structured-concurrency scope that started them | `jstack`, `kill -3` (the program keeps running); `jcmd <pid> Thread.dump_to_file -format=json` | Always on | JDK 21 documentation (JEP 444, JEP 453), from memory |
| Rust / Tokio | Tasks, their spawn location, busy and idle time, waker counts; a task dump with each task's await chain | `tokio-console` over a live connection; `Handle::dump()` | Only in a build with `--cfg tokio_unstable` (and `--cfg tokio_taskdump` for the dump) | Tokio documentation, from memory |
| Kotlin | Every coroutine, its state, its creation stack and where it is suspended | `kotlinx-coroutines-debug` / `DebugProbes.dumpCoroutines()` | Only when the debug agent is installed | kotlinx.coroutines documentation, from memory |

The robust runtimes (Erlang, Go, Java) keep the view always on and pay for it
everywhere. Tokio and Kotlin make it a choice of the build, as the owner asked.
Go's dump ends the program; Java's leaves it running, which is what an operator
looking at a live service wants.

## 3. Options weighed

Weights of ADR-258.

| Option | Safety | Zero cost when unused | Usefulness | Result |
| :--- | :--- | :--- | :--- | :--- |
| A. Always on, as Erlang and Go | = | refuses it: every pause pays a store in every program | + | not chosen |
| B. Behind a compiler option, dumped on a signal (this decision) | = | + | + | chosen |
| C. Behind a compiler option, a live connection a tool reads (tokio-console, `observer`) | = | + | ++ | later (section 7); both B and C were wanted, B first |
| D. An in-program call listing the tasks (`task::running()`) | = | + | for the program, not for the operator | not chosen here |

## 4. Decision

### D1. The option.

The `[build]` key `task-view` takes `"yes"` or `"no"`
(the default `"no"`), spelled as `reentrancy-check`; any other word is refused,
not guessed at. With `"no"` the program carries nothing of this ADR: no
record, no handler, no thread, no bytes in the binary. It is a dimension of
the build's cache key.

### D2. What is recorded, with the option.

For each task: its number, the
function it runs and the place it was started (file and line), the task that
started it (the tree of ADR-async-v7), and when it started. At every point
where a task pauses, the compiler writes one static place number into the
task's record before it pauses: the file, line and function of the pause, and
the `std` call it waits in. The call gives the kind of wait: a timer (and
until when), I/O (and on what), a channel, a join, a lock. The wait's start
time is written beside it. The cost is one store per pause and one per wait's
start; the place table is static data.

### D3. Who writes, who reads.

A task writes only its own record, with
relaxed atomic stores; the dump reads the records without stopping a worker.
A dump may show a task one pause late; it never shows a place the task never
was.

### D4. The signal.

On `SIGQUIT` (Windows: Ctrl+Break) the program writes the
dump and keeps running. It does not exit, unlike Go. `nikaia tasks PID` sends
the signal and prints the dump. Without the option `SIGQUIT` keeps the
platform's meaning.

### D5. The dump.

One entry per task, as a tree under the task that started
it: number, function and start place, how long it has run, and either
"running" or where it waits (place, kind, what on, for how long). The dump is
written to a file in the temporary directory named after the process
(`nikaia-tasks-PID.txt`, replaced by the next dump), and one line on standard
error names the file. `nikaia tasks PID` reads that file.

### D6. Where the code lives.

The signal handler is a platform primitive
(ADR-platform-layer-v1): it sets a flag and wakes one dump thread through a
pipe, with no decision in it. The dump thread, the walk over the records and
the text of the dump are Nikaia. The place numbers are written by the
compiler's emitter.

## 5. Consequences

* A hang that the compiler could not refuse is found without a debugger: the
  operator sends the signal and reads where each task waits.
* A program built without `task-view` is byte for byte the program it was
  before this ADR.
* The place table grows the binary of a program built with the option by one
  entry per pause point.
* `SIGQUIT` changes meaning in a program built with the option; the manifest
  says so, and `nikaia build` lists it.

## 6. What this does not decide

* **The live connection** (option C): a stream of start, pause and end events
  a tool reads while the program runs, as tokio-console and Erlang's
  `observer`. It is a later decision, filed beside this one; it overlaps with
  "Decision: a record-and-replay mode" ([#1580](https://github.com/Nikaia-Foundation/Nikaia/issues/1580)).
* **An in-program list of tasks** (option D) and **a name given to a task at
  its start**: not chosen here; the start place names a task well enough for
  the dump.
* **A dump on a fatal stop** (Erlang's crash dump): not decided.
* **Stacks below the pause point**: the dump names where the task paused, not
  the calls that led there.

## 7. Where it is specified

To be written into Part III (`30-nikaia-tooling.md`: the `[build]` key
`task-view` and `nikaia tasks PID`) and Part II (the runtime's behaviour on
`SIGQUIT` with the option) by the build issue that implements it.
