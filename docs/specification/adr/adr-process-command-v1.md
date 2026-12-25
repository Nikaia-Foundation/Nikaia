# ADR-process-command-v1: A command is a value built by a chain, and only its ending decides how it runs

**Status:** Accepted
**Date:** December 20, 2026 (owner's decision on
[#2198](https://github.com/Nikaia-Foundation/Nikaia/issues/2198): Q1' yes,
Q2 `std`, Q3' replace; Q1'' no literal for now, a build-time refusal of a
program name that reads as shell text instead)
**Answers:** how a Nikaia program joins programs with a pipe, redirects their
streams and chains them with `&&` / `||` without a shell, and how a call
changes when the program later needs its output, its input, the background or
a deadline
([#2198](https://github.com/Nikaia-Foundation/Nikaia/issues/2198))
**Supersedes / Related:**
[ADR-243](adr-243.md) D1, D10, D11 (`process::run` and `process::spawn` are
replaced by the endings of D3 here; their rules for the environment, `PATH`,
the deadline and the streams carry over);
[ADR-raw-sinks-1](adr-raw-sinks-1.md) D9, D10, D18, D19 (no shell; the program
and its arguments are raw sinks, at every step);
[ADR-net-serve-v1](adr-net-serve-v1.md) D1 (an operating-system resource belongs in `std`);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (starting a process and
joining two of its streams are platform primitives);
[#3609](https://github.com/Nikaia-Foundation/Nikaia/issues/3609) (text and
file tools such as `tail`, `grep`, `du` are `std` methods, not processes)

## 1. Question

Should a program say what it runs as one value, built link by link, that a
last call runs, or keep one function per way of running?

Without an answer the repository's scripts take `sh -c` for every pipe,
redirection and `&&`, which ADR-raw-sinks-1 D19 refuses
([#2723](https://github.com/Nikaia-Foundation/Nikaia/issues/2723)).

## 2. How others do it

| Language / tool | Its answer | What a change of mind costs | Source |
| :--- | :--- | :--- | :--- |
| PHP | `exec`, `shell_exec`, `system`, `passthru`, `popen`, `proc_open` | another function and another return shape; a pipe only as shell text | php.net, from memory, not checked |
| Python `subprocess` | `run(...)` or `Popen(...)` | keyword arguments for output, input and a deadline; the background is `Popen`, a new shape; a pipe is wired by hand | docs.python.org, from memory |
| Rust `std::process::Command` | a builder; `.status()`, `.output()`, `.spawn()` end it | the ending changes; a pipe passes `Stdio::piped()` by hand | doc.rust-lang.org, from memory |
| Rust crate `duct` | `cmd!(..)`; `.run()`, `.read()`, `.start()` | the ending, or one link `.pipe(..)` | docs.rs/duct, from memory |
| Scala `sys.process` | a `Seq` is a process; `!`, `!!`, `.run()` | the ending; `#|`, `#>`, `#&&`, `#||` join | scala-lang.org, from memory |
| Julia | `` `cmd` `` is a `Cmd` value; `run`, `read`, `pipeline` | the ending, or one `pipeline(..)` | docs.julialang.org, from memory |

The second family, a value and an ending, is what transfers: it needs no
garbage collector and no shell. Scala's operators do not: Nikaia has no
user-defined operators, and a named link reads the same.

## 3. Options, weighed

### Option A — one function per way of running (today: `run`, `spawn`)

```nika
let out = process::run("du", ["-scm", "--", dir])
// a pipe into `tail` has no form without `sh`
```

### Option B — a command value built by a chain; the ending runs it

```nika
let total = process::command("du", ["-scm", "--", dir])
    .pipe(process::command("sort", ["-n"]))
    .stderr(process::Stream::Discarded)
    .within(30s)
    .text()?
```

### Option C — a literal parsed at build time (`` cmd`du -scm {dir} | sort -n` ``)

Only a second layer over B: it would have to produce B's value.

### Weighed

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every new need is a new function or option, and the scripts fall back to `sh` | nothing to check across calls | a plain run is one call | two functions with the same options and different results | the shell stays in our scripts |
| **B** | a pipe or a deadline is one link | each link is an ordinary method, checked as any call | a plain run is `command(..).run()`, one call more than A | one value, three endings | links are added; the value stays |
| **C** | short for long pipelines | a grammar block to parse and check | nothing for a plain run | a second way to say B | removable, it lowers to B |

B is taken. A loses because a pipe has no form in it. C is not built now: with
#3609 the common pipe (`… | tail -1`) becomes a `String` method and needs no
second process; a literal comes when a program shows a need B does not meet.

## 4. Decision

### D1 — `process::command(program, args)` is a value, and every link returns a new one.

```nika
let base = process::command("cargo", ["build"]).dir(root)
let quiet = base.stderr(process::Stream::Discarded)
```

`process::Command` holds the program, its arguments and every setting of the
links of D2. A link changes nothing in place: it returns a new `Command`, so a
half-built command is kept, passed and reused. Building runs nothing; only an
ending of D3 starts a process.

### D2 — The links.

* **`.dir(path)`, `.env(name, value)`, `.env_remove(name)`, `.env_clear()`**:
  ADR-243 D5-D8 unchanged (the order `env_clear`, `env_remove`, `env`; `PATH`
  is the caller's; every entry is checked before anything starts).
* **`.envs(pairs)`, `.env_removes(names)`**: the list forms, for an
  environment the program computes (`Vec[(String, String)]`, `Vec[String]`);
  each is the same as its link once per entry in the list's order, so the
  chain stays one expression where a list is handed through (#4314).
* **`.stdin(Input)`**: `Input::Closed` (the default), `Inherited`, `Text(s)`
  (ADR-243 D10), and `File(path)`, which opens the file for reading before the
  start (a shell's `<`).
* **`.stdout(Stream)`, `.stderr(Stream)`**: `Stream::Captured` (the default),
  `Inherited`, `Discarded`, `File(path)` (ADR-243 D11; a shell's `>`),
  `Append(path)` (a shell's `>>`), `Tee(path)` (captured and written to the
  file, #3609 Q4), and `IntoStdout` / `IntoStderr` (a shell's `2>&1` and
  `1>&2`). A stream into itself is refused when the program is built.
* **`.within(duration)`**: ADR-243 D9's deadline, for everything the value
  runs, every step of a pipe and every branch of D4; at the deadline each
  process still running is killed as a group.
* **`.group(true)`**: the process starts in a process group of its own
  ([ADR-host-primitives-v1](adr-host-primitives-v1.md)).
* **`.pipe(next)`**: the standard output of this value is `next`'s standard
  input, as a shell's `|`. Both run at once.
* **`.and(next)`, `.or(next)`**: `next` runs after this value has ended, only
  if it succeeded (`&&`) or only if it failed (`||`).

A file of `stdin`, `stdout` or `stderr` is a path the program opens and a raw
sink of ADR-raw-sinks-1 like every other.

### D3 — Three endings, and only they decide how it runs.

* **`.run() -> Output throws IoError`**: waits for the end and gives `code`,
  `ok`, `stdout` and `stderr`. A non-zero exit is an answer, not a failure
  (ADR-243 D2).
* **`.text() -> String throws ProcessError`**: waits for the end and gives
  standard output. A non-zero exit throws, naming the program, its code and
  its captured standard error; this is the common case of a script.
* **`.spawn() -> Child throws IoError`**: starts and returns at once. `Child`
  has `id()`, `wait() -> Output` and `kill()`; ADR-243 D11's rule that a
  spawned child outlives the program unless it is waited on or killed stays,
  as do [ADR-host-primitives-v1](adr-host-primitives-v1.md)'s process group
  (`.group(true)` of D2; `kill` ends the group) and
  [ADR-external-waits-v1](adr-external-waits-v1.md)'s `wait(within:)`.
  `within` on a spawned value is refused when the program is built: a spawned
  child is ended with `kill`.

Going from a plain run to its output, its input, the background, a pipe or a
deadline is a change of the ending or one link more; nothing before it changes.

### D4 — What a joined value answers.

* **A pipe fails when any of its steps fails** (a shell's `set -o pipefail`):
  `ok` is true only when every step exited with `0`, and `code` is the code of
  the last step that did not. A step that ends because the next one stopped
  reading is not a failure of its own.
* **A pipe's captured standard error** is each step's, in the order of the
  steps; its standard output is the last step's.
* **`.and` and `.or`** answer as the last command that ran; its captured
  output follows the output of the commands before it.

### D5 — No shell, at any step.

Every step names a program and its arguments, and each is a raw sink as
ADR-raw-sinks-1 D10, D18 and D19 have it: an outside program is refused, an
outside argument that could be read as an option is refused, and a shell or
interpreter as the program is refused. Joining steps is done by `std` with the
platform's pipes, never by text handed to a shell.

### D6 — `process::run` and `process::spawn` are replaced.

`process::run(program, args; options)` is `process::command(program,
args)` with the links of its options and `.run()`; `process::spawn` the same
with `.spawn()`. Every call in the tree moves in the build of this record, and
the two functions are then removed; one way to start a program stays.

### D7 — A literal program name that reads as shell text is refused at build time.

Without a shell, `process::command("du -scm | tail", [])` looks for a program
named exactly `du -scm | tail` and fails only when it runs. The compiler
refuses a literal `program` that holds whitespace or one of `|`, `&`, `;`,
`<`, `>` (`NK2733`), and its help names the chain that says it: the words
after the first as `args`, `.pipe(..)` for `|`, `.and(..)` / `.or(..)` for
`&&` / `||`, `.stdin` / `.stdout` for `<` / `>`. An argument is not checked:
it goes to the program as one word, and `|` there is a file name or an
operand like any other.

## 5. Consequences

* A pipe, a redirection and `&&` / `||` have a form without `sh`, so
  "D19 shell as raw sink" (#2723) can move our scripts and refuse the shell
  with no allowed entry.
* A plain run reads one call longer (`command(..).run()`) than it did.
* `std` holds the joining of processes: a pipe between two children and a
  stream into another are platform primitives under ADR-platform-layer-v1,
  each one call and its error mapping.
* Part III 17 (`std::process`) is rewritten from ADR-243 to this record.

## 6. What this does not decide

* A literal over the chain (Option C): not built now (owner, 2026-12-20:
  "das andere könnten wir bei Bedarf immer noch bauen"); asked again when a
  program shows a need the chain does not meet.
* Globs (a file listing, `fs`, #3609) and here-documents (`Input::Text`
  covers them).
* Reading a running child's output piece by piece and answering it: a handle
  with a lifetime, ADR-297's question.
