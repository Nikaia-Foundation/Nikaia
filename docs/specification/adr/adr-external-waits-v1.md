# ADR-external-waits-v1: Every Wait on Something Outside the Program Can Carry a Deadline, and Running Out Is a `task::TimedOut` the Program Catches

**Status:** Accepted
**Date:** December 13, 2026 (owner, decided with the supervisor on [#3527](https://github.com/Nikaia-Foundation/Nikaia/issues/3527), option B of the decision paper)
**Answers:** [#3527](https://github.com/Nikaia-Foundation/Nikaia/issues/3527), in part - how a program gets out of a wait on I/O that never answers. The supervisor's liveness check (option E) is refused (section 6); a runtime check for a global hang (option C) is not decided here.
**Supersedes / Related:**
[ADR-wait-order-v1](adr-wait-order-v1.md) (waits between tasks, refused by the compiler; its section 6 left this open);
[ADR-326](adr-326.md) D8 (`net::Connection::read(within:)`, the model for this one);
[ADR-346](adr-346.md) D4 and [ADR-async-v7](adr-async-v7.md) D17 (`join(within:)`, `task::TimedOut`);
[ADR-iterator-v2](adr-iterator-v2.md) D9 (`resumes`);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (the wait with a deadline is a platform call);
[ADR-termination-v1](adr-termination-v1.md) (why option E is refused)

## 1. Question

Since ADR-wait-order-v1 a program cannot hang in a wait between its own
tasks. It can still hang on the outside world: a peer that never sends, a
server that never accepts, a child process that never ends, a standard input
that stays open and silent. No compiler can see the other side, so no
compiler can refuse that hang.

The owner's goal (this issue): a program does not simply hang, it can get out
by itself, and a program that does not use the way out pays nothing for it.
Today it can only partly do so. `net::Connection::read(within:)` and
`process::run(within:)` exist, but `process::Child::wait`, `net::connect`,
`net::Listener::accept`, `net::Connection::write`, the `net::Stream` and
`io::Stream` reads and every read of standard input wait with no limit, and
nothing can be written around them.

## 2. How others do it

| Language | A wait on the outside world |
|---|---|
| Go | `SetDeadline` on every `net.Conn`; `context.WithTimeout` for the rest; `exec.CommandContext` for a child |
| Erlang | `receive ... after`, `gen_tcp:recv(S, 0, Timeout)`, `gen_server:call` with 5 s by default |
| Java | `Socket.setSoTimeout`, `Process.waitFor(timeout, unit)`; `System.in` has none |
| Rust / Tokio | `tokio::time::timeout` around any future |
| Pony | no blocking wait; a timer actor |

Every one of them leaves it to a deadline. None makes a hang on the outside
world visible without one.

## 3. Options

The decision paper on #3527 weighed six options (A-F). This ADR is option B
without B2:

* **A, do nothing**, misses the goal: some waits cannot be bounded at all.
* **B2, a default deadline in the manifest**, is refused: a library cannot
  know the right number for its caller, and a hidden default turns a slow peer
  into an error nobody wrote.

## 4. Decision

### D1 - Every std call that waits on the outside has a `within:` form

These calls take `within: time::Duration`:

| Call | What waits | Form |
|---|---|---|
| `io::read`, `io::read_to_string`, `io::read_line`, `io::read_exact` | standard input | `(within)` entry, as `read(within)` |
| `io::lines`, `io::byte_lines`, `io::bytes` | standard input, per step | a `within:` option; each step waits at most `d` |
| `io::Stream::read` | standard input, a pipe, a file | `(within)` entry |
| `net::connect` | the peer's accept | a `within:` option beside `tls:`; the handshake counts |
| `net::Listener::accept` | the next peer | `(within)` entry |
| `net::Connection::write` | room in the socket | `(within)` entry |
| `net::Stream::read` | the peer | `(within)` entry |
| `process::Child::wait` | the child's end | `(within)` entry |

Those that have one already stay as they are: `net::Connection::read(within:)`
(ADR-326 D8), `process::run(within:)`, `join(within:)` and `par_iter(within:)`.

A call without an option list gets a separate `(within)` entry in
`std.contracts`, as `net::Connection::read(within)` has. A call with an option
list gets one more option.

`net::serve` and `Listener::serve` keep their own timers (ADR-326 D6, D8).
`fs` calls get none: a file answers. A named pipe is read through
`io::Stream::file`, which D1 covers.

### D2 - Running out throws `task::TimedOut`, and what was waited on stays usable

When the time runs out first, the call throws `task::TimedOut`, the error
`read(within:)` and `join(within:)` throw. The call's contract lists it in
`throws`. What was waited on stays as it was, so the program decides what
comes next:

* **A read** consumes nothing. Bytes that came before the deadline but do not
  yet make a line stay in the buffer for the next read.
* **A step of `io::lines`, `io::byte_lines` or `io::bytes`** throws a
  `task::TimedOut` that resumes (`resumes(task::TimedOut)`, ADR-iterator-v2
  D9). A `catch` at the loop's end that handles it reads on.
* **`accept`** leaves the listener listening.
* **`connect`** leaves nothing open.
* **`Child::wait`** leaves the child running; `kill` ends it. This is unlike
  `process::run(within:)`, which ends the child itself, because `run` holds
  the child and `wait`'s caller does.
* **`write`** that runs out has sent part of the bytes at most. A peer that
  saw half a message cannot be talked to in order again, so `write(within:)`
  closes the connection before it throws.

```nika
use std::io
use std::task
use std::time

fn main() throws {
    let name = io::read_line(within: 30.seconds()) catch {
        match error {
            task::TimedOut => { println("no answer, using the default"); "guest" }
            else => throw error
        }
    }
    println(f"hello {name ?? "guest"}")
}
```

### D3 - No cost where it is not written

The calls without `within:` are unchanged. The deadline rides the same
readiness registration or I/O-worker request as the call's own wait, with the
time left on it, as `read(within:)` does (ADR-326 D8): no task, no timer
thread and no counter per call. A program that writes no `within:` runs the
same instructions it runs today. The builder shows this with callgrind
(`docs/measuring.md`) on a program that reads standard input without
`within:`, before and after.

### D4 - What is Rust

The wait with a deadline is a platform call (ADR-platform-layer-v1), one per
kind of wait: on standard input, on a socket's readiness, and on a child's
end. Each is declared in `std.contracts`, with its error mapping to
`task::TimedOut` and no decision in it. The `(within)` entries, the resuming
step of the walks and `write`'s close are Nikaia.

## 5. Consequences

* Every wait on the outside world can be bounded; a program that hangs there
  hangs where a `within:` was not written.
* No new error type and no new error code: `task::TimedOut` is the one way a
  deadline ends.
* `std.contracts` gains the entries of D1; their `throws` lists
  `task::TimedOut`.

## 6. What this does not decide

**E, the supervisor's liveness check, is refused** (owner, 2026-12-13). A
supervised child that makes no progress for `d` would be treated as crashed.
The only hang left once every external wait can take a `within:` is a loop
that never pauses and waits on nothing. That is not a wait but a loop that
does not end, and such a loop is not unnoticed: the compiler asks of every
loop and recursion whether it ends (ADR-termination-v1), and `while true`
marks the one meant to run for ever. A liveness check could not stop such a
child either, since a task is cancelled only at a pause point it never
reaches; it could only start a replacement beside it.

These options from #3527 stay open there:

* **C, a runtime check for a global hang**: the paper recommends refusing it.
* **D, making a partial hang visible**: belongs to "Decision: a program can see
  its running tasks" (#3513).
* **F, compiler-inserted pause checks in loops**: refused in the paper for its
  cost; open with C.

## 7. Where it is specified

* Part III 17.1, `std::io`: the `(within)` forms and the resuming step (D1, D2).
* `std.contracts`: each entry of D1, with `task::TimedOut` in `throws`.
