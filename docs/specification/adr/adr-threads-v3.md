# ADR-threads-v3: There Is One Build; How Many Threads Run the User's Code Is `user-pool`, Each Value's Representation Comes from the Crossing Analysis, a Program Links Only the Runtime Parts It Reaches, and a Library's Own Parallel Path Pays Its Start Where It Runs

**Status:** Accepted
**Date:** December 13, 2026 (D10 added, supervisor by the owner's goal, #3753); December 13, 2026 (D9 added, owner, #3711); threads-v1 December 1, 2026 (D1-D8, owner, #3027)
**Answers:** whether the build switch `user-parallelism` stays, and what decides
a value's representation without it
([#3027](https://github.com/Nikaia-Foundation/Nikaia/issues/3027)); which runtime parts a program links, without a second build of `std`
([#3711](https://github.com/Nikaia-Foundation/Nikaia/issues/3711)); whether a library's own parallel path, std's UTF-8 check of a large text, binds its thread functions at the program's start
([#3753](https://github.com/Nikaia-Foundation/Nikaia/issues/3753))
**Supersedes / Related:**
the next version of
threads-v2, archived in [`docs/history/adr`](../../history/adr/README.md) (D1-D9 keep their numbers, nothing decided differently; D10 added), which was the next version of threads-v1 (D9 added);
[ADR-016](adr-016.md) D2 and D3 (a large text is checked in parallel chunks): kept, D10 says where its threads come from;
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (a platform call with no decision in it): the lookup D10 asks for is one;
[ADR-002](adr-002.md) D4's rule of one compiled `std` per machine and re-entrancy setting, never one per feature: kept, and D9 holds the runtime's parts to it;
[ADR-263](adr-263.md) D1 (a file operation on an idle runtime runs on the calling thread): the case of a program that links no pool;
[ADR-037](adr-037.md) D2, D3 and D5 (the switch, and where it lives): superseded; D4 and D6 lose the switch;
[ADR-312](adr-312.md) D10 (at `no` every count is plain): superseded by D3 and D6 here;
[ADR-037](adr-037.md) D7 and D8 (a count is plain only where the analysis proves nothing crosses; no way to ask for the cheaper count): unchanged, now the only rule;
[ADR-281](adr-281.md) D1-D4 (a lock is `Local` or `Crossing` per value, and both report re-entry alike): unchanged;
[ADR-tether-v1](adr-tether-v1.md) D28 (a keep's count is decided by the same walk): unchanged;
[ADR-055](adr-055.md) D4 (the switch decides how many threads the executor has): now `user-pool` decides it;
[ADR-119](adr-119.md) D1 (a bare-metal target pins the switch to `no`): now it pins `user-pool` to one;
[ADR-363](adr-363.md) (the toolchain's package lowered at `yes`): moot;
[ADR-372](adr-372.md) D7 (at `no` a parallel fold is its sequential fold): now at one worker;
[ADR-async-v7](adr-async-v7.md) D20 (where tasks run in parallel): now at more than one worker;
[ADR-002](adr-002.md) D4 and Part III 13.2's rule that `std`'s Nikaia half lowers the same at every build option: reworded by D5

## 1. Question

Should the build switch `user-parallelism` (`no`: nothing the user wrote runs
concurrently; `yes`: it may) stay, or should there be one build whose values
each get their representation from the crossing analysis, with the number of
threads chosen at run time?

The switch makes two programs of one source: a second dimension of the build
cache, a question every user of a library has to answer, and a program built at
`no` that cannot use a second core without a rebuild. What it buys at `no` is
cheaper code: every count plain, every lock a borrow flag, no pool and one
deterministic order. The analysis that gives a value that cheaper code at `yes`
wherever nothing crosses already exists (ADR-037 D7, ADR-281), so the question is
whether the switch still earns its cost, and it had to be decided before
Pool start for tasks in a parallel build (#3011) gave the switch a further
meaning at `no`.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `Rc` or `Arc`, `RefCell` or `Mutex`, chosen by hand per type | the programmer decides, and a library picks for every caller | the standard library documentation |
| Swift | every count atomic | an atomic per retain and release, in every program | from memory, not checked; biased counting was studied for it (Choi et al., PACT 2018) |
| CPython without the GIL | biased counting: non-atomic for the owning thread, atomic otherwise | a check on every count operation | PEP 703 |
| Lean 4 | an object is marked shared when it reaches another thread; until then its count is non-atomic | a check on every count operation | from memory, not checked |
| Go, OCaml 5 | a garbage collector | the question does not arise | — |

What does not transfer: the collectors, and Rust's choice by hand, which
ADR-037 D8 refuses. Lean's is the closest: it makes the same split per object,
but at run time with a check on every operation. Here the split is made per
allocation class at compile time, so the plain case carries no check.

## 3. Options, weighed

The source a developer writes is the same under every option; what differs is
what decides the representation and how many threads run.

```nika
let hits = Shared[Locked[i32]](0)
task::scope(|s| {
    for _ in 0..=4 { s.spawn(|| hits.update(|n| n + 1)) }
})
```

### Option 0 — Keep the switch

`[build] user-parallelism` stays a project key. `no` stays as cheap as it is;
the two programs per source, the cache dimension and the rebuild stay too.

### Option A — The switch for the root project only

Libraries are always built open and the root project decides. This is close to
today already, since libraries are source built at the root's setting
([ADR-286](adr-286.md) D15); the switch moves and is still there.

### Option B — One build with cheaper primitives everywhere

Biased counts and biased locks: a non-atomic path for the owning thread, an
atomic path otherwise. No analysis is needed, but every operation pays a check:
counted with Callgrind, **+8 instructions per clone-and-drop pair** over `Rc`
and **+6 per borrow** over `RefCell`
([#3027](https://github.com/Nikaia-Foundation/Nikaia/issues/3027), *Measured*).

### Option C — One build, representation per value, plus a second whole-program instantiation for one thread

As D below, and the compiler also emits the whole program instantiated with
nothing crossing; the runtime runs that copy when it finds `user-pool = 1`.
At one thread the code is exactly today's `no`, but every program carries up to
twice the code of the functions that touch a crossing class, whether or not it
is ever run at one thread.

### Option D — One build, representation per value

The switch goes. Each allocation class gets the representation the crossing
analysis proves for it: plain count and borrow-flag lock where nothing crosses,
atomic count and crossing lock where something may. `user-pool` sets the number
of threads at run time. What remains at one thread (an atomic on a value the
program text lets cross, which at one thread cannot) is left to a later
compile-time option.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **0** | every project answers a question only some need | the developer chooses the build | none at `no`; at `yes` as D | two programs per source | nothing to undo |
| **A** | as 0, for root projects | as 0 | as 0 | the switch moves, the split stays | nothing to undo |
| **B** | every operation pays for the crossing case | the compiler does nothing | +8 / +6 instructions per operation, everywhere | one representation | the check stays in every binary |
| **C** | every binary pays the size of the one-thread copy | the compiler does it | none at run time; up to 2× code | one build | a second instantiation to take out of the emitter |
| **D** | only values that may cross pay | the compiler does it | the plain code wherever nothing crosses | one build, one rule per value | a value wrongly proven not to cross is a race; the floor and the seeds (ADR-037 D7) already guard it |

## 4. Decision

Option D (owner, 2026-12-01). 0 and A keep a switch whose work the analysis now
does per value; B makes the common case pay on every operation; C makes every
binary pay for the one-thread case, which is the special case (D1). The cost D
accepts, the atomics left on values the text lets cross when only one thread
runs, is the special case's, and a later option takes it away (§6).

### D1 — There is one build. The switch `user-parallelism` is removed.

The user's code may always run on more than one thread; the checks have never
read the switch (ADR-037 D4 and D6, [ADR-005](adr-005.md) §1 Group B), so no
program's verdict changes. `[build] user-parallelism` in `nikaia.toml`,
`--user-parallelism` and `NIKAIA_USER_PARALLELISM` are gone, and so is the
dimension of the build cache's key. A manifest that still names the key is
refused with a message that names `user-pool`.

### D2 — How many threads run the user's code is `user-pool`, at run time, one included.

`user-pool` in `nikaia-runtime.toml` (Part III 13.3b) is the number of workers,
with `0` the threads the process may run on, as today. The pool starts at the
first spawn that needs it, so a program that never spawns starts no worker.
`task::cores()` is the pool's size.

### D3 — A value's representation comes from the crossing analysis, and from nothing else.

A count is plain where the analysis proves that nothing crosses a thread with
its value, and atomic everywhere else (ADR-037 D7, with D8's refusal of a way to
ask for the cheaper one); a lock is `Local` or `Crossing` by the same proof
(ADR-281); a keep's count likewise (ADR-tether-v1 D28). These rules held at
`yes` and now hold for every program. ADR-312 D10, which made every count plain
at `no`, has nothing left to apply to.

### D4 — A function that receives both kinds is instantiated per kind, as a generic is.

Where a function is reached by a value that may cross and by one that may not,
it gets one instance per representation, chosen at each call by what the
argument's class was proven to be, rather than both classes being merged to the
atomic floor. A container or a `dyn` that holds values of both kinds is one
class, and one element that may cross makes it a crossing class. A public
signature stays at the floor (ADR-037 D8's last row).

### D5 — `std` is instantiated like the program.

`std`'s types and functions that hold a count or a lock take the representation
as a type parameter, and rustc instantiates them in the program's crate, so the
compiled `std` in the cache stays one per machine. The rule that `std`'s Nikaia
half lowers the same at every build option holds; what it now permits is a
`Shared` or `Locked` in that half, whose representation is the parameter the
analysis picks per value at the program's use. The toolchain's own package is
no longer lowered at a setting of its own.

How the parameter is carried (the supervisor, 2026-12-03, [#3107](https://github.com/Nikaia-Foundation/Nikaia/issues/3107)):

* **Nikaia source does not show it.** A representation comes from the analysis
  and from nothing else (D3), and there is no way to ask for one (ADR-037 D8);
  a parameter the source could name would be such a way. `std`'s Nikaia half
  writes `Shared[T]` and `Locked[T]` as the program does.
* **In the lowered Rust it is one parameter `R: Repr`**, a trait whose
  associated types are the count (`Rc` or `Arc`) and the lock (`RefCell` or
  `Mutex`), with the two implementations `Plain` and `Crossing`. One parameter
  carries both, since D3 decides count and lock of a value by the same proof.
* **It carries as a generic does.** A `std` type that holds a `Shared`, a
  `Locked` or a type that has the parameter takes it too, transitively; a `std`
  function that names such a type takes it.
* **`std`'s ledger records it as a type parameter** of the item, so a program
  compiled against the cached `std` sees which items take it.
* **The emitter picks the argument at each use** from the class the analysis
  proved for the value at that use (D4): `Plain` where nothing crosses,
  `Crossing` elsewhere; a public signature of the program stays at the floor
  (D4), so it passes `Crossing`.

### D6 — At one worker, a run keeps today's `no` order.

At `user-pool = 1` the executor is the program's own thread: no worker thread
starts, the tasks of a group interleave on it at their suspension points in the
order `no` gave them ([ADR-055](adr-055.md) D4's first row), and a parallel fold
is its sequential fold ([ADR-372](adr-372.md) D7). A run at one worker is as
deterministic as a run at `no` was. Only at more than one worker does a task run
on the pool ([ADR-async-v7](adr-async-v7.md) D20).

### D7 — A target without threads runs one worker.

On a target without threads (a bare-metal target, [ADR-119](adr-119.md) D1;
`wasm32-unknown`, ADR-037 D1) `user-pool` is one and cannot be raised; it was
the switch's `no` there before.

### D8 — The program is not instantiated a second time for one thread.

No copy of the program with nothing crossing is emitted for the runtime to pick
at start (Option C). A binary does not grow for the one-thread case.

### D9 — A program links only the runtime parts it can reach; the entry installs them, not a build option.

The user's pool, stdin and socket readiness, timers and admission are linked
into a binary only where the program, its packages included, can reach a
`spawn`, a parallel walk or fold, a timer, a socket or stdin readiness. The
compiler works that out over the whole program; where it cannot tell, the part
stays (fail closed). The `fn main` the emitter writes installs exactly those
parts, and `std` reaches them only through what was installed:

* **never through a runtime value it matches on.** A value such as
  `UserCode::Sequential` handed to `rt::start` keeps every arm reachable, so
  every arm is linked;
* **never through a Cargo feature or a `cfg`.** There is one compiled `std` per
  machine and re-entrancy setting (ADR-002 D4, D1 here). `nikaia check`, `run`,
  a script, a test beside the build and `build` all use that one, and no path to
  a compile builds `std` a second time because a program reaches fewer parts.

The linker drops what nothing installs, with the dynamic imports it would
need. A program that installs no pool runs a file operation on the calling
thread (ADR-263 D1). `user-pool` (D2) still sets how many workers a program
that links the pool runs.

The probe (December 13, 2026; one `rt` rlib for all three, release build) counts
the undefined dynamic symbols:

| `fn main` | `pthread_create` imported | undefined dynamic symbols |
| :--- | :--- | :--- |
| never reaches the pool | no | 68 |
| `rt::start(UserCode::Sequential)`: a runtime value, as before D9 | yes | 74 |
| `rt::install(&rt::POOL)` | yes | 74 |

### D10 — A library's own parallel path pays its start where it runs, never at the program's start.

A part of `std` or a package that runs work on threads of its own, outside the
runtime parts of D9 and below any `spawn` the program writes (std's UTF-8
check of a text over 1 MiB, ADR-016 D2), looks the thread functions up the
first time that path runs (`dlsym` of `pthread_create`, `pthread_join` and the
core count), and never imports them. An imported function is bound by the
loader before `main` runs (full RELRO binds every import at start), so an
import costs every program that links the path, though most never take it; a
lookup on first use costs only the run that takes it, and full RELRO stays.

The lookup is a platform primitive (ADR-platform-layer-v1): one call each,
with no decision in it. A lookup or a thread start that fails leaves its work
to the calling thread, which gives the same answer, more slowly.

The probe (December 13, 2026; release, LTO, one codegen unit; the thread path
not taken) counts:

| program | undefined dynamic symbols | total Ir |
| :--- | :--- | :--- |
| no threads | 61 | 407,798 |
| `std::thread::spawn` behind a branch not taken | 73 | 420,137 |
| `pthread_create`/`pthread_join` looked up with `dlsym` behind the same branch | 62 | 408,204 |

yaml's `load` (#3753), which checks its input as text and starts no task, went
from 84 to 78 undefined dynamic symbols: `pthread_create`,
`pthread_attr_init`, `pthread_attr_setstacksize`, `pthread_attr_getguardsize`,
`pthread_setname_np` and `sched_getaffinity` gone, `dlsym` added.

## 5. Consequences

* **A library's parallel path costs a program nothing at start** (D10): a
  program that checks only small texts binds no thread function, and the first
  large text pays one lookup.
* **A binary carries only the runtime it can reach** (D9). A yaml load that
  starts no task imports no thread, timer or directory function, and the `std`
  cache keeps one entry per machine.
* **A program runs on every core by default.** The switch's default was `no`;
  `user-pool`'s default is `0`. A program whose meaning was the same at both
  settings (every program, by ADR-005 §1 Group B) keeps its meaning; one that
  wants today's single order sets `user-pool = 1`.
* **One program per source, one cache entry per machine.** A library's user no
  longer answers a question about its build.
* **What `no` made cheaper stays cheaper wherever nothing crosses**, and the
  values that cross pay atomics only where they cross, which is cheaper than
  `yes` was for a function reached by both kinds (D4).
* **The cost accepted:** at one worker, a value the program text lets cross
  keeps its atomic count and its crossing lock, though no second thread exists.
  Callgrind counts a lock-prefixed atomic as one instruction, so that cost is a
  timed one: ADR-037 D6 records +9 ns per clone-and-drop pair.
* **The compiler gains work**: the per-kind instances of D4, `std` over the
  representation parameter (D5), and the lazy pool (D2); the emitter, the
  manifest, the CLI, the cache key and std's runtime lose the switch.
* Part I 1.2, Part II 11.2 and 12.1-12.7, Part III 13.2, 13.3, 13.3b and the
  records listed above under *Related* are rewritten to say what holds now, with
  a note naming this record.

The work is carried by
[#3027](https://github.com/Nikaia-Foundation/Nikaia/issues/3027) and the issues
it lists.

## 6. What this does not decide

* **A compile-time option "one thread only"**, which gives every value the
  plain representation and which a target without threads turns on by itself:
  "Compile-time option "one thread only"" ([#3033](https://github.com/Nikaia-Foundation/Nikaia/issues/3033)).
  It is a performance option and is weighed when it is built, against a timed
  measurement of the atomics left at one worker.
