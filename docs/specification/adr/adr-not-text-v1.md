# ADR-not-text-v1: `NotText` Says Where, and the Line Number Costs Only Those Who Keep It

**Status:** Accepted
**Date:** December 6, 2026
**Answers:** should the `NotText` error carry the bad bytes, their line number and their byte offset, and who pays for counting them? ([#3410](https://github.com/Nikaia-Foundation/Nikaia/issues/3410))
**Supersedes / Related:** [ADR-023](adr-023.md) D4 (the variants of an error type are closed, so a payload is a lasting commitment), D10 (the error stays pointer-sized); [ADR-stream-buffers-v1](adr-stream-buffers-v1.md) (a stream's bytes are counted buffers, so a view into them is not a copy); [ADR-loop-failure-v2](adr-loop-failure-v2.md) D8 (a caught bad line reads on from the next)

## 1. Question

When bytes that are not UTF-8 reach a place that wants text, what does the
`NotText` failure tell the program that catches it, and what does the success
path pay so that it can?

A program that reads a log line by line and meets one bad line wants to log
the bytes, say where they were and go on (ADR-loop-failure-v2 D8). With a
payload of only the source's name it can do neither. Because the variants of
`io::IoError` are closed (ADR-023 D4), the payload chosen now stays.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `std::str::Utf8Error` gives `valid_up_to()` and `error_len()`; `BufRead::lines` returns an `io::Error` of kind `InvalidData` and the bytes are lost | nothing on success; the line number is the caller's own `enumerate()` | from memory, not checked |
| Python | `UnicodeDecodeError` carries the object, `start` and `end`; reading a file in text mode does not know the line | the whole chunk is kept in the error | from memory, not checked |
| Go | `bufio.Scanner` hands out bytes and never fails on encoding; checking is the caller's (`utf8.Valid`) | nothing, and nothing found | from memory, not checked |
| Java | `MalformedInputException` carries the input length only; `BufferedReader` replaces by default | the position is lost | from memory, not checked |

No mainstream reader counts lines for the error's sake. Where a line number
appears, the caller counts it. What does not transfer: Python and Java copy,
where a Nikaia stream can hand out a view of its counted buffer at no cost.

## 3. Options, weighed

### Option A — A record payload, line counted always

```nika
tally() catch {
    match error {
        io::IoError::NotText(t) => eprintln(f"{t.what}:{t.line ?? 0}: bad bytes at {t.offset}")
        else => throw error
    }
}
```

### Option B — A record payload, line counted on by default and switched off by an option

```nika
for line in io::lines(numbered: false) { … }   // a benchmark: nothing is counted per line
```

### Option C — A record payload without a line; the caller counts

```nika
let mut n = 0
for line in io::lines() { n += 1; … }          // n is the line when a step fails
```

### Option D — Leave the error as it is

The bytes are reached through `io::byte_lines()` or a grammar over a stream. `io::byte_lines()` is now specified (Part III 17.1, #3426): standard input one line at a time as `Bytes`, from the buffer `io::lines()` reads from, counted in the same count, and failing only where the input cannot be read.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every line pays for a failure most inputs never have | the line is there | one add per line, always, with no way out | one payload everywhere | a benchmark cannot remove the cost |
| **B** | a program that cannot afford it says so once | the line is there unless the program said no | one add per line by default; none with `numbered: false` | one payload; only `line` is absent in the one mode that asked | the default can be turned around later without changing a pattern |
| **C** | nobody pays who does not count | every program that wants it writes the counter | none | `line` is never there for a stream but is for a file | the common wish needs boilerplate |
| **D** | — | the program cannot recover or report | none | — | a later change of payload breaks every pattern |

## 4. Decision

### D1 — `NotText` carries a record: where it came from, the bytes, the offset and the line.

`io::IoError::NotText(io::BadText)`, where `io::BadText` has
`what: String` (where the bytes came from: a file's name, `standard input`),
`bytes: Bytes` (the line that holds the first bad byte, from after the
previous `\n` up to and without its own `\n`; a view of the buffer it was
read into, never a copy), `offset: i64` (the first bad byte's position from the
start of the input, counted from 0) and `line: i64?` (its line, counted from
1). One variant keeps the list ADR-023 kept short; a record keeps the payload
pointer-sized (ADR-023 D10).

### D2 — Nothing about the failure is computed before it happens, except where it cannot be found afterwards.

The bytes, and the line where the whole input is still in hand, are found on
the failure path. Where the input is whole (a mapped file, `Bytes.text()`, a
file read whole), the line is the count of `\n` before the bad byte, counted
when the failure is made; the success path counts nothing.

### D3 — A stream's offset is always kept.

Bytes a stream has dropped cannot be counted again, so a stream reader keeps
where its current buffer starts in the input: one add per refill, not per line.
The offset is then the buffer's start plus the position in it, worked out on
the failure path.

### D4 — A stream's line is counted by default, and `numbered: false` switches it off.

`io::lines` takes the option `numbered: bool = true`. With it, the reader
counts the lines it hands out, one add per line, and `line` is set. With
`numbered: false` nothing is counted per line and `line` is `null`; a program
that cares for every instruction, or a benchmark, says so once. `read_line` and
`read_exact` keep the count of the reader they share.

Why: an error that says where it happened is what a program wants by default
(B over C), but no program is made to pay for it without a way out (B over A,
weight D3). D lost because the payload is a lasting commitment and the bytes
are already in a buffer that can be viewed for free.

## 5. Consequences

* Every pattern `io::IoError::NotText(what)` becomes `NotText(t)` with
  `t.what`; the change is one migration of std, the tests and the tools.
* A stream reader carries two more integers. With the default, a line costs one
  add more, measured against the reader before this change and recorded where
  `docs/measuring.md` says; if the count shows more than about one per cent of
  a line's work, the build counts per buffer from the newline masks it already
  has, which keeps the rule and moves the cost to a refill.
* The build is "The `NotText` of a line read from a stream carries the raw line, its number and its byte offset" ([#3410](https://github.com/Nikaia-Foundation/Nikaia/issues/3410)).

## 6. What this does not decide

* Whether other readers that hand out lines (`fs::lines`, a grammar over a
  stream) take the same option: each takes it when it is built, by this record.
