# ADR-output-buffering-v1: Standard Output Is Line-Buffered at a Terminal and Block-Buffered Elsewhere, and Is Emptied Before the Program Waits

**Status:** Accepted
**Date:** December 1, 2026 (owner's decision)
**Answers:** when text written to standard output leaves the process, and how
a program chooses otherwise
**Supersedes / Related:**
[ADR-348](adr-348.md) D2: no `Drop` in `std` has an effect outside the process; it still holds, the buffer is emptied by an explicit step of the runtime's end.
[ADR-392](adr-392.md) D1, D2: a failed write throws `io::IoError`; a write that fails when the buffer is emptied throws it at the call that empties it (D6).
[ADR-platform-layer-v1](adr-platform-layer-v1.md): the terminal test and the write are platform primitives; when to empty is Nikaia.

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

* `Line`: what was written is emptied at the end of every line, as today.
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

Besides a full buffer and a line end in `Line`, the buffer is emptied:

1. **When a thread of the runtime parks**: no task on it can run, so it is
   about to wait on input, a channel, a `join`, a timer or a child process.
   The write is submitted as an operation of its own before the park, so no
   other task waits on it.
2. **Before a blocking read of standard input** in a program that reads
   without the scheduler, once per read of a block, not per line.
3. **Before standard error is written**, so the two appear in the order the
   program wrote them where they share a terminal or a file.
4. **Before a child process is started**, so its output follows what was
   printed before it.
5. **At the end of the program**, on every end: `main` returning, a failure
   leaving `main`, `process::exit` ([ADR-343](adr-343.md) D1). This is a step
   of the runtime's end path, written there; it is not a `Drop`, so
   [ADR-348](adr-348.md) D2 holds.

A buffer with nothing in it is not written; each point costs a test.

### D4 — Standard error is not buffered.

`eprintln` and `eprint` write at once, as everywhere: they are diagnosis
([ADR-398](adr-398.md)) and must arrive even when the program dies next.

### D5 — The buffer belongs to `std` and has a fixed size.

One buffer per process, shared by every thread under the lock that already
orders writes, 8 KiB. Its size is not part of the contract.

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

* A program writing into a pipe or a file writes once per 8 KiB instead of
  once per line, without a line of its own; the cost a program printing its
  input pays in system calls falls to the cost of the copy into the buffer.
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
