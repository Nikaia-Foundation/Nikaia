# ADR-touch-kinds-v2: Standard Input, the Clock, the Environment, a Channel, a Task Handle, a Child Process and a Database Are Resources a Touch Set Names; What Reaches Beyond Them Keeps No `touches` Line

**Status:** Accepted
**Date:** December 22, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** which resource kinds `touches` may name, so that the 50 public `std`
functions without a touch set can get one
([#3211](https://github.com/Nikaia-Foundation/Nikaia/issues/3211)),
and which one a database statement reaches ([#4632](https://github.com/Nikaia-Foundation/Nikaia/issues/4632))
**Supersedes / Related:** takes every
decision of the record before with its number; D1 gains a row, D7 is new.
[ADR-database-v2](adr-database-v2.md) D26: the two methods of a connection.
[ADR-292](adr-292.md) D3: a touch set says which resources an operation reaches; what cannot be read reaches everything.
[ADR-288](adr-288.md) D11: a word joins the vocabulary when a `std` entry needs it; D15: there is no `touches = "sync(f)"`; D23: `lock`, named by the parameter that holds it.
[ADR-net-serve-v1](adr-net-serve-v1.md) D4: `socket`, naming no socket.
[ADR-async-v7](adr-async-v7.md) D46: `NK2104` compares the touch sets of what runs beside each other, and skips a task whose set is unknown.

## 1. Question

Which resources may a `touches` line name besides `file(path)`, `stdout`,
`stderr`, `args`, `lock` and `socket`, and is reading each of them a read or a
write?

The list is closed (`KNOWN_KINDS` in `compiler/order.nika`): a word outside it
reaches everything. Reading standard input, the clock and the environment,
waiting on a channel or a handle, and working a child process have no word,
so every function that does one of them has no `touches` line, and `NK2104`
skips every task that calls one (ADR-async-v7 D46). That is most code that
races.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Koka | effect rows name the effect: `console`, `fsys`, `ndet` (clock and random), `div` | a row per function, written or inferred | Koka book, from memory, not checked |
| Haskell | one `IO` for everything; finer only through libraries (effect systems, `STM`) | no compiler can tell two `IO` actions apart | from memory |
| Rust | nothing on functions; `Send`/`Sync` on values, `&mut` on places | a race on a resource outside memory is not seen | from memory |
| Java (JMM), Go race detector | memory only; a channel operation is a synchronisation point, not a conflict | channels and locks order, everything outside memory is unchecked | from memory |

What transfers: an effect is named by the resource it reaches, and the clock is
named although nothing writes it (Koka's `ndet`). What does not: Koka's rows
are types the user writes; here the vocabulary is the compiler's and `std`'s.

## 3. Options, weighed

### Option 0 — Keep the list

Every function above keeps no line. Sound, and `NK2104` stays blind to most
concurrent code; that is the issue's complaint.

### Option A — `touches = []` wherever no kind fits

Settles the check and is wrong: to a repetition an empty set is a permission
(two `time::now()` calls are not one), and two `io::read_line()` calls do not
both get the line. [#3146](https://github.com/Nikaia-Foundation/Nikaia/issues/3146)
gave `time::sleep` and `task::yield` an empty set because a pause reaches
nothing; a read of the clock or of a stream reaches something.

### Option B — One word per resource, with the read/write the resource really has

The table in D1. Per-value resources (a channel, a handle, a child) are named by
the parameter that holds them, the way `lock` is (ADR-288 D23).

### Weighed

B is the only option that is both sound and lets the check see the code it was
built for. The cost is seven words in a closed list and their rows here.

## 4. Decision

### D1 — The vocabulary is this list, and it stays closed.

| kind | the resource | a read | a write |
| :--- | :--- | :--- | :--- |
| `file(path)` | the file the parameter names (ADR-292 D3) | reads it | changes it |
| `stdin` | standard input (D2) | - | every read |
| `stdout`, `stderr` | the two output streams | - | every write |
| `args` | the arguments the program was started with | reads them | - |
| `lock`, `lock(p)` | a lock, or the one `p` holds (ADR-288 D23) | `get`, `access` | `set`, `update` |
| `socket` | any socket (ADR-net-serve-v1 D4) | reads | writes |
| `clock` | the clocks (D3) | every read | - |
| `env` | the environment variables and paths the process was started with (D4) | every read | - |
| `channel(p)` | the channel `p`'s end belongs to (D5) | - | `send`, `recv` |
| `handle(p)` | the task `p` is a handle of (D5) | - | `join`, `cancel`, `detach`, `start` |
| `process(p)` | the child process `p` is (D5) | `id` | `try_wait`, `wait`, `kill` |
| `database(p)` | the database behind the connection `p` (D7) | a statement that only reads | every other statement |

Two touches of different kinds never conflict; two of one kind conflict where
one of them writes and, for a named kind, both name the same thing. A word
outside the list reaches everything (ADR-292 D3). The list grows by a new
version of this record, not by a word in `std.contracts`.

**Why closed.** A kind the compiler does not know would be disjoint from every
kind it does; a typo would buy an overlap. **Rejected:** an open list.

### D2 — Reading standard input is a **write** to `stdin`.

`io::read`, `io::lines`, `io::read_to_string`, `io::read_line` and
`io::read_exact` touch `["stdin write"]`. Reading a stream consumes it: two
reads do not get the same bytes, so the read/read rule that lets two file reads
overlap would be wrong here.

### D3 — Reading a clock is a **read** of `clock`, and never `[]`.

`time::now`, `time::since_epoch` and `time::Instant::elapsed` touch
`["clock read"]`. Nothing writes a clock, so between tasks a clock read
conflicts with nothing; but the set is not empty, so nothing that takes an
empty set as *may repeat or drop this* treats two readings as one. A pause
still touches nothing ([#3146](https://github.com/Nikaia-Foundation/Nikaia/issues/3146)):
it waits for the clock and does not read it for the program. A measurement
inside one task (`now`, work, `now`) keeps its order because statement order is
the written order ([ADR-292](adr-292.md) D1), not because of the touch set.

**Rejected:** `[]` (Option A); no line (Option 0, the clock is read in most
tasks that time anything).

### D4 — Reading the environment is a **read** of `env`.

`env::var`, `env::vars`, `env::pairs`, `env::temp_dir`, `env::current_exe` and
`env::current_main` touch `["env read"]`. `std` has no function that changes
the environment; one that does would write `env`.

### D5 — A channel, a task handle and a child process are resources of their own value, named by the parameter that holds them.

As `lock(p)` (ADR-288 D23): the entry names the parameter (`channel(self)`),
and through a call the parameter is the argument's binding, so two tasks
working on two channels do not conflict and two on the same binding do.

* `channel::Sender::send` and `channel::Receiver::recv` write `channel(self)`:
  a send changes the queue and a receive takes from it. A `Sender` and its
  `Receiver` are two bindings and do not conflict: a send beside a receive is
  what a channel is for, and the channel orders them itself.
* `join` (all forms), `cancel`, `detach` and `start` of `TaskHandle` and
  `task::ChildHandle` write `handle(self)`.
* `process::Child::id` reads `process(self)`; `try_wait`, `wait` and `kill`
  write it.

A clone of an end or a handle is another binding and is not seen as the same
resource; that is the limit ADR-288 D23 accepts for a lock, and ADR-281 D30's
refusal of an alias analysis is why.

**Rejected:** one unnamed word per kind, as `socket` (ADR-net-serve-v1 D4): every two
tasks with a channel each would conflict, which is the common case and not the
exception.

### D6 — What reaches beyond these resources keeps no `touches` line, and its entry says why.

No line means *reaches everything* (ADR-292 D3), and for these that is the
truth:

* `process::run` and `process::spawn`: the child can do anything, and it
  inherits the streams.
* `process::exit`: it ends everything.
* `supervisor::run`: it runs children whose bodies are the program's.
* `mem::allocations`, `mem::usage`, `thread::id`: they report on the run
  itself, which every allocation or move to another thread changes. A
  `memory` kind would conflict with nearly every statement and only pretend to
  be finer than *everything*.
* `task::Admission::decide`, `supervisor::Restart::decide`: trait methods,
  whose implementations answer for themselves (ADR-288 D25).

A function that reaches no resource at all touches `[]` and needs no kind.
`supervisor::Backoff::new` is not one: it seeds its jitter from
`time::since_epoch` (#2467), so it touches `clock read`.

### D7 — A database is a resource of its own, named by the parameter that holds the connection.

A statement on a connection reads or writes `database(p)`, as `lock(p)` and
`channel(p)` name their parameter (D5). Which of the two it is, the driver says
([ADR-database-v2](adr-database-v2.md) D23, D26). The socket or the file the
statement travels through is not named beside it.

Two tasks that read through one connection do not conflict. Two of which one
writes do, as with every kind (D1). Two connections to the same database are
two bindings and are not seen as one; the database orders what arrives over
them, and D5 names the reason for this limit.

**Rejected:** `socket write` for every statement: the question is as much a
write to the socket as the change is, so nothing that uses a database could be
seen to only read. One unnamed `database`: a program with two databases would
see every statement on one meet every change on the other.

## 5. Consequences

* `contracts::touch` and `KNOWN_KINDS` gain `stdin`, `clock`, `env`, `channel`,
  `handle`, `process` and `database`; the per-value four take the parameter
  mapping `lock` has.
* A task that reads input, the clock or the environment, or works a channel,
  a handle or a child, is checked by `NK2104` where it used to be skipped;
  tests that relied on the skip are rewritten as #3146 did.
* The comment above the touch list in `std.contracts` and Part III 13.5's
  `touches` row list this vocabulary.

## 6. What this does not decide

* The functions that run a lambda or change what they are handed
  (`Vec::retain`, `sort_by`, `Entry::and_modify`, ...): they stay without a
  line for the reason `std.contracts` gives (ADR-288 D15); a form that says
  *plus what the lambda reaches* is not decided here.
* `endpoint(url)` for outgoing requests (ADR-292 D3's table): no `std`
  function needs it yet.
