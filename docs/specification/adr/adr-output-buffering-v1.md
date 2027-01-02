# ADR-output-buffering-v1: Standard Output Is Line-Buffered at a Terminal and Block-Buffered Elsewhere, and Is Emptied Before the Program Waits

**Status:** Accepted
**Date:** December 1, 2026 (owner's decision); D5 replaced December 10, 2026
(owner's decision, [#3494](https://github.com/Nikaia-Foundation/Nikaia/issues/3494));
D3.4, D3.5 and D5.5 changed December 13, 2026 (owner's decision,
[#3759](https://github.com/Nikaia-Foundation/Nikaia/issues/3759)): the order a
task's end gives, no registry of the threads' buffers; D5.1's buffer 64 KiB,
December 14, 2026
([#3496](https://github.com/Nikaia-Foundation/Nikaia/issues/3496)); a writer of the
program's refused, December 14, 2026
([#3838](https://github.com/Nikaia-Foundation/Nikaia/issues/3838))
**Answers:** when text written to standard output leaves the process, and how
a program chooses otherwise
**Supersedes / Related:**
[ADR-348](adr-348.md) D2: no `Drop` in `std` has an effect outside the process; it still holds, the buffer is emptied by an explicit step of the runtime's end.
[ADR-392](adr-392.md) D1, D2: a failed write throws `io::IoError`; a write that fails when the buffer is emptied throws it at the call that empties it (D6).
[ADR-platform-layer-v1](adr-platform-layer-v1.md): the terminal test and the write are platform primitives; when to empty is Nikaia.
[ADR-races-v1](adr-races-v1.md) D1: what arrives whole is a call or a `whole` block, not a line (D5.2, D5.3); the order of units across tasks stays open.
[ADR-net-serve-v1](adr-net-serve-v1.md) D12: a panic ends its task only, so it empties only its thread's buffer (D5.6).
[ADR-async-v7](adr-async-v7.md) D2, D11: no task outlives its group, `main` waits for detached tasks, and a handle's window ends where it is joined; so a task's end orders its output before the code that waits for it (D3.6), and no thread empties another's buffer (D5.5).

## 1. Question

Text written by `println` and `print` goes through a buffer: when is that
buffer written out, and how does a program choose another policy?

Today every line is written as it ends, wherever standard output goes. A
program that writes many lines into a pipe or a file pays one system call per
line: the same program printing each line of its input, written in Rust,
runs 95.6 M instructions with Rust's line buffer and 42.6 M with a block
buffer ([#3018](https://github.com/Nikaia-Foundation/Nikaia/issues/3018)). Buffering
by block instead is what C does off a terminal, and it is the source of the
best-known surprise of Unix pipes: a program in the middle of
`tail -f log | grep x | cut -f1` holds its output until the buffer is full, so
the user sees nothing. The question is how to have the first without the
second, and what the program writes to choose.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| C stdio | Line-buffered when `isatty(1)`, fully buffered otherwise; `stderr` unbuffered; `setvbuf` and `fflush` choose; flushed by `exit` | The pipe surprise above: GNU `grep --line-buffered`, `sed -u`, `stdbuf -oL` and `unbuffer` exist only to undo it | C11 7.21.3; glibc `setvbuf(3)`, `stdbuf(1)` |
| Rust `std` | `stdout` always a `LineWriter`, whatever it is connected to; a program wanting blocks wraps it in `BufWriter` by hand | One `write` per line into a pipe; the fast form is written by every program that needs it | `std::io::Stdout` docs, Rust 1.8x |
| Go | `os.Stdout` unbuffered; `bufio.Writer` by hand, flushed by hand | One `write` per `Print`; a forgotten `Flush` loses the tail | `os`, `bufio` package docs |
| Python 3 | Line-buffered at a terminal, block-buffered otherwise; `-u`, `PYTHONUNBUFFERED`, `print(flush=True)`, `sys.stdout.reconfigure(line_buffering=True)` | The same pipe surprise as C, and an environment variable that changes every program | `sys.stdout` docs, Python 3.12 |
| Node.js | Writes to a pipe are asynchronous (queued in the event loop), to a file or terminal synchronous | Order and loss at `process.exit` depend on what stdout is | Node `process.stdout` docs, "from memory, not checked" in detail |

What transfers: the terminal test (`isatty`) is the reliable signal that a
person reads the output, and every runtime that buffers by block pays the pipe
surprise. What does not: C and Python have no runtime that knows when the
program is about to wait. Nikaia has one: every pause of a task goes through
the runtime's scheduler (Part II 12), and every blocking read through `std`.

## 3. Options, weighed

### Option A — Line-buffered always (today, Rust)

```nika
for line in io::lines() { println(line) }   // one write per line, to a pipe too
```

### Option B — C's rule: by line at a terminal, by block otherwise

```nika
for line in io::lines() { println(line) }   // fast into a pipe, but in
                                            // `tail -f | prog | cut` nothing
                                            // appears until 8 KiB are written
```

### Option C — C's rule, emptied before the program waits, with an API

```nika
for line in io::lines() { println(line) }   // fast into a pipe; when the
                                            // input runs dry, what was printed
                                            // is written before the read waits

io::stdout().buffering(io::Buffering::Line)  // a program that wants every line
io::stdout().flush()                         // and one that wants a point
```

### Option D — Option B or C chosen by an environment variable

```sh
NIKAIA_STDOUT=line ./prog
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | Every program writing into a pipe pays a call per line | The developer wraps stdout by hand to go fast | One system call per line off a terminal | Like Rust | Cheap to change later, slow meanwhile |
| **B** | The interactive pipe pays: it sees nothing | The developer learns `--line-buffered` | None | Like C | The surprise lands on users, who cannot fix it |
| **C** | Only a program that waits without the runtime knowing (D7) writes a `flush` | The runtime finds the waits | One call per buffer, plus at most one per wait, which already costs a call | One rule, every mode emptied at the same points | A missed wait shows as late output; the API fixes it in the program |
| **D** | The user of the program pays, by knowing a variable | Nothing found by the compiler or runtime | As B or C | A variable no other part of `std` reads | Every program's behaviour depends on its environment |

C is chosen. D is refused: a setting belongs to the program, through an API; a
program that wants an environment variable reads it and calls the API itself.

## 4. Decision

### D1 — Standard output has three modes: `Auto`, `Line` and `Block`.

`io::stdout().buffering(mode)` sets it, with `mode` an `io::Buffering`:

* `Line`: what was written is emptied at the end of every `print` or
  `println` call, with or without a line end, so a prompt or a progress mark
  needs no `flush` (D5.4).
* `Block`: what was written is emptied when the buffer is full and at the
  points of D3.
* `Auto`, the default: `Line` when standard output is a terminal, `Block`
  otherwise. The test is made once, at the first write.

A program sets the mode before or between writes; setting it empties what was
written under the previous mode first.

### D2 — `io::stdout().flush()` empties the buffer now.

It throws `io::IoError` as a write does ([ADR-392](adr-392.md) D1). It is the
point a program names where the runtime cannot see one (D7).

### D3 — The buffer is emptied before the program waits, in every mode.

Besides a full buffer and the end of a call in `Line`, the buffer is emptied:

1. **When a thread of the runtime parks**: no task on it can run, so it is
   about to wait on input, a channel, a `join`, a timer or a child process.
   The write is submitted as an operation of its own before the park, so no
   other task waits on it.
2. **Before a blocking read of standard input** in a program that reads
   without the scheduler, once per read of a block, not per line.
3. **Before standard error is written**, so the two appear in the order the
   program wrote them where they share a terminal or a file.
4. **Before a child process is started**, so its output follows what was
   printed before it: the buffer of the thread that starts it. What other
   tasks printed before is already written by their end (6); what tasks
   still running print has no order to the child's output (D5.5).
5. **At the end of the program**, on every end: `main` returning, a failure
   leaving `main`, `process::exit` ([ADR-exit-v1](adr-exit-v1.md) D8). This is a step
   of the runtime's end path, written there, and it empties the buffer of
   `main`'s thread: every other task has ended before, and emptied at its end
   (6), since none outlives its group and `main` waits for the detached ones
   ([ADR-async-v7](adr-async-v7.md) D2). It is not a `Drop`, so
   [ADR-348](adr-348.md) D2 holds.
6. **When a task ends**, every kind of task: one with a handle, one in a
   group, a `par_iter` piece, a detached one; whether it returns, throws or
   is cancelled. Its thread's buffer is emptied before the task's result is
   published, so what the task printed comes before what the code that waits
   for it prints next ([ADR-async-v7](adr-async-v7.md) D11).
7. **When a task is suspended at a wait** and may go on on another thread of
   the runtime: its thread's buffer is emptied before the task is handed
   back, so a task's own calls never sit in two buffers and come out in their
   order.
8. **When a task is started**, on the pool, on a thread of its own or as a
   `par_iter` walk: the buffer of the thread that starts it, so what the
   starter printed before comes before what the task prints, as 4 does for a
   child process. Added December 14, 2026: without it a task's text could
   come before the line its starter printed first (the build of #3495,
   test `async_deferred_runs_from_start`).

A buffer with nothing in it is not written; each point costs a test. Where
the compiler proves that a task cannot print, it leaves the points 6 and 7 of
that task out.

### D4 — Standard error is not buffered.

`eprintln` and `eprint` write at once, as everywhere: they are diagnosis
([ADR-398](adr-398.md)) and must arrive even when the program dies next.

### D5 — Each thread has its own buffer; what arrives whole is a call or a `whole` block.

*Replaces (December 10, 2026, [#3494](https://github.com/Nikaia-Foundation/Nikaia/issues/3494))
the first D5: "One buffer per process, shared by every thread under the lock
that already orders writes, 8 KiB." That buffer cost a lock, a copy into it, a
line-end test and an atomic per line: 48.7 M instructions for 100,000 lines
into `/dev/null`, against 39.1 M for the Rust reference at the same
optimisation and 36.1 M at its best.*

1. **One buffer per runtime thread**, 64 KiB; its size is not part of the
   contract, and no program sets it. `print` and `println` format straight
   into it, with no lock and no copy of a finished text. A text of about
   4 KiB or more is not copied: the buffer and the text go out together in
   one `writev` during the call.
   A `print` inside a `Display` that another `print` is formatting is staged
   and comes before the outer call's text, as it did; a depth kept per thread
   finds it.
2. **The unit is the call.** What one `print` or `println` call writes arrives
   on the descriptor whole, whatever line ends it holds. A call that does not
   fit the rest of the buffer empties the buffer first; a call larger than the
   whole buffer goes out as one `writev` under the descriptor's lock.
3. **A `whole` block makes one unit of several calls**, for a record that may
   not be cut, such as a JSON object written in parts:

   ```nika
   io::stdout().whole fn {
       print("{\"id\": ")
       print(f"{id}, \"rows\": [")
       for row in rows { print(f"{row},") }
       println("]}")
   }
   ```

   The block is a method taking a trailing lambda (Part I 5.3). Inside it the
   buffer is not emptied in the middle of the unit: it grows instead. A unit
   that grows past a bound of `std`'s takes the descriptor's lock and writes
   through to its end, while the other threads go on filling their own
   buffers. A serializer writes straight into the buffer, with no copy. When
   the block throws, what it wrote is still one unit and the throw passes on.
   Calls that belong together but are not in a block are not found by the
   compiler; the block's documentation says so.
4. **At a terminal, every call is emptied at its end** (`Line`, D1), with or
   without a line end: no `flush` after a prompt or a progress mark. A
   `whole` block at a terminal is emptied at its end.
5. **Into a pipe or a file**, a buffer is emptied when it is full and at the
   points of D3. The thread that empties takes the descriptor's lock for its
   one `write`; the lock is needed because a pipe write of more than 4096
   bytes is not atomic. **Every point empties the buffer of its own thread
   only**; no thread reads or empties another's, so there is no registry of
   the threads' buffers and no lock or atomic on the buffer itself. The order
   across threads comes from the points where the program itself orders its
   tasks: a task's end (D3.6) and a task's suspension (D3.7) write what it
   printed before the code that waits for it goes on, so a `join`, the end of
   a group, starting a child (D3.4) or a task (D3.8) and the end of the program (D3.5) find
   the text they follow already written. A thread that ends empties its own.
   D3.1 and D3.2 empty the buffer of the thread that parks or reads; writing
   to standard error (D3.3) empties the writing thread's own buffer. `flush`
   and `buffering` empty the calling thread's buffer. The order of text
   printed before a channel send or a `SharedMut` release, against what the
   receiving task prints after, stays open
   ([ADR-races-v1](adr-races-v1.md) D1): those are not points.
6. **A panic empties the buffer of its own thread.** It ends only its task
   ([ADR-net-serve-v1](adr-net-serve-v1.md) D12); the other threads' buffers stay theirs. A panic
   that ends the program is an end of the program (D3.5). On a target that
   traps instead of unwinding nothing runs after the trap, and what was
   buffered is lost, as it is without this decision.
7. **No timer.** A buffer is not emptied because time has passed. A program
   that wants a live log off a terminal sets `Line` or calls `flush` (D7).

What a reader sees: into a pipe, the output of different threads arrives in
blocks of whole calls, never one call cut by another; their order stays open
([ADR-races-v1](adr-races-v1.md) D1). A terminal sees what it saw before.

Weighed and refused:

* **One buffer per process, with a cheaper write** into it: about as fast as
  the reference, not below it; the lock per call stays.
* **Per-thread buffers only in `Block`**: a second path for no visible gain,
  since at a terminal the call is the unit as well.
* **A writer thread** that the others hand their text to: it costs a thread, a
  hand-off per buffer and latency, and loses the back-pressure of a full pipe
  on the thread that writes.
* **Each thread writing straight to the descriptor**: one system call per
  call, the cost the buffer exists to avoid.
* **A registry of the threads' buffers** that a child start and the end of
  the program empty (the first text of D5.5, December 10, 2026): it needs a
  lock or an atomic on every buffer for every call, so another thread can
  reach it, which costs about the lock D5 removes; and it does not give the
  order a `join` implies ([#3759](https://github.com/Nikaia-Foundation/Nikaia/issues/3759)).
  A task's end and suspension give that order, and the program's structure
  ([ADR-async-v7](adr-async-v7.md) D2) leaves nothing for a registry to do.
* **A buffer size the program sets** (December 14, 2026,
  [#3496](https://github.com/Nikaia-Foundation/Nikaia/issues/3496)): 64 KiB
  is what a program writing gigabytes asks for. 10 M lines of 64 bytes
  (640 MB) cost the producer 0.036 s user and 0.135 s system time into a
  file, against 0.023 s and 0.141 s for Rust with a 64 KiB `BufWriter` and
  0.066 s and 0.223 s with the 8 KiB buffer before; more than 64 KiB saves
  no system call a pipe would take whole. A larger buffer is `std`'s to
  choose when a measurement shows it, not a control.
* **A writer of the program's beside `print`** (a handle like Rust's
  `BufWriter` that skips the per-thread unit bookkeeping; December 14, 2026,
  [#3838](https://github.com/Nikaia-Foundation/Nikaia/issues/3838)): a
  `print` of a 64-byte `Bytes` costs 33.0 M instructions per million calls
  against 18.7 M for a 64 KiB `BufWriter`, but the per-thread buffer has no
  lock either, so the gap is the call's bookkeeping, which the automatic
  path can shed. The automatic is made to reach the reference first; where
  a program needs a run of calls with no per-call bookkeeping, the control
  is the `whole` block (3), whose calls take the fast path. A second way to
  write standard output is not added.
* **Emptying at every channel send and `SharedMut` release** as well: a test
  on every send and release of every program for an order
  [ADR-races-v1](adr-races-v1.md) D1 leaves open; a program that needs it
  calls `flush` before the send (D7).

### D6 — A write that fails while emptying throws where the emptying was asked.

A failure while emptying at a full buffer, a line end, `buffering` or `flush`
throws `io::IoError` from that call. A failure at a point of D3 that is not a
call of the program (1, 2, 4) is kept and thrown by the next `print`,
`println` or `flush`; a failure at the end (D3.5) ends the program as an
`io::IoError` leaving `main` does ([ADR-392](adr-392.md) D2).

### D7 — What the runtime cannot see is the program's to name.

A wait inside foreign code (a Rust or C library that blocks in its own call)
and a long computation that writes and never waits are not seen: their output
stays in the buffer until it is full, the program waits through `std`, or it
ends. Such a program calls `flush()` or sets `Line`. A platform primitive in
`std.contracts` that blocks empties the buffer before its call, as D3.2.

### D8 — No environment variable chooses the mode.

`std` reads none for this. A program that wants one reads it and calls
`buffering` itself.

## 5. Consequences

* A program writing into a pipe or a file writes once per 64 KiB instead of
  once per line, without a line of its own; the cost a program printing its
  input pays in system calls falls to the cost of formatting into its
  thread's buffer, with no lock per call (D5).
* Into a pipe, the lines of different threads arrive in blocks of whole calls
  instead of interleaved line by line; a terminal sees what it saw before.
* `tail -f log | prog | cut -f1` shows each line as it comes: when the input
  runs dry the read waits, and before it waits the buffer is emptied. No
  `--line-buffered` flag is needed in a Nikaia tool.
* A parent and a child exchanging lines over two pipes do not deadlock on a
  line the parent holds in its buffer: the parent waits for the answer, and
  empties before it waits.
* A write failure, such as a reader that closed the pipe, can be thrown one
  call later than the write that caused it (D6). The output a terminal sees is
  unchanged.
* `std` holds a buffer whose content has an effect outside the process; it is
  emptied by the runtime's end path, explicitly, which is what
  [ADR-348](adr-348.md) D2 requires of such a value. Part III 17 states the
  modes and `flush`.
* The build is [#3056](https://github.com/Nikaia-Foundation/Nikaia/issues/3056).

## 6. What this does not decide

* A buffer for a `File` or a socket a program opens: those are written as the
  program writes them, and a buffer there is its own question when a program
  needs it.
