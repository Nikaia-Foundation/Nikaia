# ADR-byte-lines-v1: A Line of `io::byte_lines()` Says Whether a Newline Ended It, and a Line Longer Than Its Cap Is an Error

**Status:** Accepted
**Date:** December 18, 2026 (owner)
**Answers:** can a program that reads standard input line by line give back its last byte faithfully, and is it safe from a line too long to hold? ([#4053](https://github.com/Nikaia-Foundation/Nikaia/issues/4053), first reported in [#4049](https://github.com/Nikaia-Foundation/Nikaia/issues/4049))
**Supersedes / Related:** [ADR-not-text-v1](adr-not-text-v1.md) Option D (`io::byte_lines()` hands out every line as `Bytes`, and fails only where the input cannot be read; this record changes what a step hands out and adds a failure); [ADR-loop-failure-v2](adr-loop-failure-v2.md) D8 (a `catch` at a loop's end handles a failed step, and a step that `resumes` reads on); [ADR-http-server-v1](adr-http-server-v1.md) D2 (a limit is an option with a safe default, named `_cap`); [ADR-023](adr-023.md) D4 (the variants of `io::IoError` are closed); [ADR-external-waits-v1](adr-external-waits-v1.md) (`within:` on the same walk)

## 1. Question

`io::byte_lines()` hands out each line of standard input whole, without its
`\n`, and a final line without a newline is still a line (Part III 17.1). Two
things a line filter needs cannot be said with it:

1. **Was the last line ended by a newline?** A program that must change nothing
   but what it means to change (a log scrubber, a formatter, a `sed`-like tool)
   writes the newline back either always or never, and so changes an input whose
   last line had none, or one whose last line had one.
2. **A line too long to hold.** One corrupt "line" of several gigabytes is read
   into memory whole before the program sees any of it and can refuse it.

Without an answer every such program reads `io::bytes()` and splits the lines
itself: a line across two chunks, the last line and the limit, the same subtle
loop each time. The language promises that a programmer does not have to think
about memory to be safe, and an unbounded line breaks that promise by default.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Go | `bufio.Scanner` has a maximum token size, 64 KiB by default, settable with `Buffer`; a longer line stops the scan with `ErrTooLong`. `ScanLines` drops the newline and does not say whether the last line had one | bounded by default; the last newline is lost | from memory, not checked |
| Rust | `BufRead::lines` drops the newline and has no limit; `read_until` keeps the `\n`, so the caller sees it; a limit is the caller's own `take` | unbounded by default | from memory, not checked |
| Python | iterating a file hands out each line with its `\n`, so the last line shows whether it had one; `readline(size)` bounds one read, iteration has no bound | unbounded by default | from memory, not checked |
| Java | `BufferedReader.readLine` drops the line terminator and has no limit | unbounded, and the last newline is lost | from memory, not checked |

Go is the only one of these that is bounded by default, and it makes an
over-long line an error rather than cutting it. Python and Rust's `read_until`
answer question 1 by keeping the newline in the line, which every caller then
strips. What does not transfer: a Nikaia stream can hand out a view of its
counted buffer, so the line record below costs no copy.

## 3. Options, weighed

### Option A — Leave it to `io::bytes()`

```nika
// the split every such program writes: a line across two chunks, the cap, the last line
for chunk in io::bytes() { … }
```

### Option B — An option that changes the item: `io::byte_lines(max: n)`

```nika
for line in io::byte_lines(max: 65536) {      // without max: a Bytes; with it: a record
    out.write(line.bytes)
    if line.ended { out.write("\n") }
}
```

Each step hands out the first `n` bytes, the line's full length and whether a
newline ended it; without the option, `Bytes` as today.

### Option C — Two separate additions

```nika
for line in io::byte_lines(max: 65536) { out.write(line); out.write("\n") }
if !io::ended_with_newline() { … }               // a query after the walk
```

### Option D — Always a record, always a cap, and an over-long line is an error

```nika
use std::io

fn main() throws {
    let mut out = io::stdout()
    for line in io::byte_lines() {               // capped at 1 MiB unless line_cap: says otherwise
        out.write(line.bytes)
        if line.ended { out.write("\n") }
    } catch {
        io::LineTooLong(t) => eprintln(f"line {t.line}: {t.length} bytes, left out")
    }
}
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every program with either need writes the split | the developer writes the loop | none | — | each copy of the loop has its own bugs |
| **B** | only a program that names `max` is safe | the developer must remember the limit; without it the gigabyte line is back | none | the item's type depends on an option | the default stays unsafe |
| **C** | the full length of a cut line is lost, and a cut is silent | the developer remembers the limit and a query after the walk | none | a state query after a walk is a new kind of entry | as B, and the cut is invisible |
| **D** | only a program meeting an over-long line handles it, and must | safe without a word; the newline is in the record | one comparison per refill against the cap; the record is a view and a flag | one item type always; a limit with a default, as `http::listen`'s caps | a cap that is too low for some input is raised by one option, and the error says so |

D3 and D2 pull against B and C: both stay free by default but leave the
dangerous case to the developer's memory. D pays a comparison per refill and a
migration of the existing `byte_lines` walks, and keeps the promise.

## 4. Decision

### D1 — A step of `io::byte_lines()` hands out an `io::ByteLine`.

`io::ByteLine` has `bytes: Bytes` (the line without its `\n`, owned as the line
is today) and `ended: bool` (whether a `\n` ended it). Every line but the last
has `ended == true`; the last has `false` exactly where the input's last byte
is not `\n`. An input that ends in `\n` has no empty line after it, as today.
The item type is the same with every option.

### D2 — A line is capped, at 1 MiB unless `line_cap:` says otherwise.

Declared `io::byte_lines(; line_cap: i64 = 1048576)`, after the `;` as every
option of a walk, beside `within:`; called `io::byte_lines(line_cap: 65536)`,
without the `;`, since the call has no main argument before it. The cap counts the line's bytes without its `\n`. The
reader never holds more than the cap and one buffer of a line: memory is
bounded by default, and a program that reads longer lines names its cap.
A cap below 1 is refused where it is a constant and panics where it is not.

### D3 — A line longer than its cap fails the step with `io::LineTooLong`, and the walk reads on after it.

`io::LineTooLong` is an error type of its own, not a variant of `io::IoError`
(whose variants are closed, ADR-023 D4). Its payload is a record:
`head: Bytes` (the line's first `line_cap` bytes, a view of the buffer they were
read into), `length: i64` (the line's full length without its `\n`), `ended:
bool` (as D1) and `line: i64` (its line, counted from 1 in the reader's count,
ADR-not-text-v1 D4). The reader reads the rest of the line and drops it,
holding nothing of it, so the length is known when the step fails. The step
`resumes(io::LineTooLong)`, so a `catch` at the loop's end that handles it
reads on with the next line (ADR-loop-failure-v2 D8); a program that does not
handle it fails, as with any failed step.

**Why an error and not a cut.** A cut line looks like a whole line, and a
program that does not compare the length passes on a changed line without
knowing. An error makes the special case visible where it happens and asks the
program to say what it does with it (D1 of ADR-258: the special case pays).
A program that wants the cut writes it in the `catch`, with `t.head`.

### D4 — `io::byte_lines(within:)` takes the same option and hands out the same record.

## 5. Consequences

* Every `for line in io::byte_lines()` reads `line.bytes` where it read
  `line`; the change is one migration of `std`, the tests and the guide. The
  text of Part III 17.1 says what D1-D4 say.
* A program that reads standard input line by line as bytes is bounded in
  memory without naming a limit, and can give back its input byte for byte.
* A legitimate line over 1 MiB now fails where it was read before; the error
  names its length and line, and `line_cap:` raises the cap.
* The cost is one comparison per refill and one flag per line, measured against
  the reader before this change as `docs/measuring.md` says.

## 6. What this does not decide

* Whether `io::lines()` (text) takes the same cap and the same record. It has
  the same two gaps; it is asked when it is next changed, by this record.
* Whether `fs::lines` and a grammar over a stream take a line cap: each takes it
  when it is built, by this record.
