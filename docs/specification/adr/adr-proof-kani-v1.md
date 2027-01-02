# ADR-proof-kani-v1: Kani checks the prover's proofs on the emitted Rust, in a mode of its own

**Status:** Accepted
**Date:** 2026-11-22
**Answers:** Can a second, independent tool check the proofs that let the
compiler drop a bounds or overflow check, without anyone paying for it who does
not run that check? (the owner, 2026-11-22; the work is the issues in section 5)
**Supersedes / Related:**
* [ADR-prover-checks-v2](./adr-prover-checks-v2.md): a proved check is dropped (D11); a dropped check
  lowers to a `proven` call behind a `debug_assert` (D10), which stops a wrong
  proof "in every build that keeps debug assertions"; every level is held to
  the same output (D8).
* [ADR-002](adr-002.md) D5: a Nikaia build has `debug-assertions = false`,
  with no key to change it. Not changed here: section 4, D7.
* [ADR-prover-loops-v1](adr-prover-loops-v1.md): a loop's invariants are found (D5), each one used is
  checked (D4) and kept in `nikaia.proofs` with its origin; a `for` counts its
  turns (D13).
* [ADR-prover-found-facts-v1](adr-prover-found-facts-v1.md): the callers' facts become a function's facts (D1),
  its frame is derived (D2), both are kept in `nikaia.proofs` (D3); derived is
  not promised (D4).
* [ADR-270](adr-270.md): the prover; a proof read from `nikaia.proofs` is
  checked again when read (D19, D20).
* [ADR-prover-walk-v1](adr-prover-walk-v1.md) D11, D13: a length is at most
  2^63-1, and below 2^60 where its elements take space; these are axioms.
* [ADR-001](adr-001.md) D1: one toolchain builds; a checker on another
  toolchain (Miri today) checks and builds nothing that ships.
* [ADR-platform-layer-v1](adr-platform-layer-v1.md): new code in this mode is
  Nikaia; the emitter is `.nika`.

## 1. Question

Should the proofs behind every dropped check be checked a second time, by a
tool that shares no code with our prover, and if so, how is that tool handed
what the prover knows, and who pays for it?

Today a dropped check rests on one prover. A wrong proof is undefined behaviour
in every build (ADR-prover-checks-v2 D10), and the only second line ADR-prover-checks-v2 names, a build
that keeps debug assertions, is never run: ADR-002 D5 switches them off in
every build, the suite's included. A wrong fact is found only where a test
happens to take the path that breaks it. The question has to be decided here
because the answer touches the emitter, which every build runs, and the CI,
which every push runs.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Kani (Rust, bounded model checker on CBMC) | Checks a Rust crate for panics, overflow and undefined behaviour (an unchecked add that overflows, `get_unchecked` past the end); function contracts (`requires`, `ensures`, `modifies`) and loop contracts (`loop_invariant`, `loop_modifies`, `loop_decreases`) turn a bounded check into an unbounded one where they hold | Nightly toolchain of its own; `-Z function-contracts -Z loop-contracts` are unstable; loop contracts on `for` only over array, slice, `Iter`, `Vec`, `Range`, `StepBy`, `Chain`, `Zip`, `Map`, `Enumerate`; invariants are not checked for side effects; a missing `loop_modifies` target fails the proof | github.com/model-checking/kani, `CHANGELOG.md` (0.63 contracts compose, 0.64 `loop_modifies`, 0.66 `for` loops, 0.68 `loop_decreases`) and `docs/src/reference/experimental/loop-contracts.md` |
| SPARK (Ada) | GNATprove proves the contracts; the same contracts compile to run-time checks (`-gnata`) for the tests | A second build with checks on for testing; proofs and tests share one contract language | from memory, not checked |
| Frama-C (C) | One contract language (ACSL); WP proves it deductively, E-ACSL turns it into run-time checks | The contracts are written by hand | from memory, not checked |
| Creusot, Prusti, Verus (Rust) | Deductive proof of a Rust crate with specifications in their own attributes or dialect | Every `std` function used needs a specification; Verus needs its own dialect of Rust | from memory, not checked |
| CompCert (C) | The compiler itself is proved correct in Coq | Years of proof work per compiler pass | from memory, not checked |

What does not transfer: SPARK and Frama-C hand-write their contracts, while
ours are found by the prover and never written by the programmer. Creusot,
Prusti and Verus would need a specification for every `nikaia_std` function
the emitted code calls. CompCert proves the compiler; we want the facts of one
program checked. Kani is the one that takes the emitted crate as it is and
needs only the facts we already have.

## 3. Options, weighed

Under every option the programmer writes the same program; the options differ
in what the compiler emits and what the CI runs. The example is a loop whose
index check the prover drops (ADR-prover-checks-v2 D3):

```nika
fn total(xs: ref Vec[i64]) -> i64 {
    let mut sum = 0
    for k in 0..<xs.len() {
        sum = sum.wrapping_add(xs[k])
    }
    return sum
}
```

Today's Rust reads `proven::read(&xs, (k) as usize)` inside
`for k in 0..xs.len() as i64 { … }`.

### Option A — nothing

The prover stays the only check; ADR-prover-checks-v2 D8's tests find what they reach.

### Option B — a build with debug assertions

Run the suite once with debug assertions on: every `proven` call checks its
`debug_assert`, so a wrong proof on a path a test takes stops the test.

### Option C — Kani on the emitted crate, without our facts

Kani unwinds every loop to a bound and checks the dropped operations; it
proves nothing past the bound and knows none of the prover's invariants.

### Option D — Kani with our facts as contracts, the `for` kept

In this mode only, the emitter writes what the prover proved as contracts on
the same code:

```rust
#[cfg_attr(kani, kani::requires(xs.len() <= (1usize << 60)))]
fn total(xs: &Vec<i64>) -> i64 {
    let mut sum: i64 = 0;
    #[cfg_attr(kani, kani::loop_invariant(0 <= k && (k as usize) <= xs.len()))]
    for k in 0..xs.len() as i64 {
        sum = sum.wrapping_add(*unsafe { nikaia_std::proven::read(&xs, (k) as usize) });
    }
    sum
}
```

Kani must prove each invariant on entry and per turn, and then checks
`proven::read` against it for every length, not up to a bound.

### Option E — as D, but the loop written as `while` in this mode

Kani's loop contracts are older for `while`; the mode would rewrite every
`for` into a `while` with its own counter.

### Option F — every loop written as `while`, in every build

As E, but the `while` is the only form, so the checked code is the shipped one.

### Option G — a deductive Rust verifier (Creusot, Prusti, Verus)

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | nobody pays | yes | none | ADR-prover-checks-v2 D10 names a build that does not exist | a wrong proof is undefined behaviour in a user's program, found by the user |
| **B** | the CI pays one run | yes | none: builds keep ADR-002 D5 | makes ADR-prover-checks-v2 D10's build real | finds only the paths the tests take |
| **C** | the CI pays | yes | none | checks the code but not the proof | proves nothing past its bound; finds what B finds and little more |
| **D** | only a run in this mode pays; normal output unchanged | yes: the facts exist, the emitter writes them | none: the contracts are written only in the mode | checks exactly the facts the drop rests on, on the shipped loop form | Kani's contracts are unstable: a release can break the mode, never a build |
| **E** | only the mode pays | yes | none | Kani proves a different program from the one shipped | a defect of the `for` lowering goes unseen |
| **F** | every program pays for a form chosen for a checker | yes | a counter and a bounds test where the range iterator had none | consistent | every build's code changes for a tool most never run |
| **G** | the mode pays | no: `nikaia_std` needs a specification per function | none | a second specification language beside ours | a large cost before the first result |

Two weights decided: D3 rules out F, and D4 rules out E and C (each checks
something other than what ships, or other than what the drop rests on). A and
B alone leave a wrong proof on an untested path in place. D and B together
check both the facts (D, for all inputs where Kani reaches) and the paths the
tests take (B), and only the run that asks for them pays.

## 4. Decision

### D1 — Kani is a mode, switched on by its own switch

The compiler has a Kani mode, switched on only by its own switch on `nikaia
test` (and the lowering it drives). Without the switch the emitted Rust is
byte for byte what it is without this decision, which a test holds. No build,
no test run and no setting other than the switch writes anything for Kani.

**Amendment 1 (supervisor, 2026-12-20, from #4414 and #4424).** Every Nikaia
`async fn` lowers to Rust async closures (`async || -> T { B }`): a group body
for `nikaia_std::task::group_paused_plain` and each task body for
`nikaia_std::joined::erase`. Kani 0.68.0 cannot compile them: kani-compiler
stops at `FIXME(async_closures)`, since its `rustc_public` does not lower
`CoroutineClosure`. In Kani mode the emitter therefore writes each one as a
closure that returns an async block, `|| async move { B }`, with the type
annotations that `?` inside `B` then needs (a turbofish on the `Ok`). This is
the same closure for every caller here, since std asks only for
`impl FnOnce() -> F` with `F: Future`. It is a spelling Kani can read, not a
narrowing, so the run names no limit for it. Without the switch the Rust stays
the same, as above. The other options are refused. A `not harnessed` line for
every `async fn` would leave the code in task blocks unchecked, which D6
amendment 2 exists to check. And 0.68.0 is the newest Kani release, so there
is no newer pin. Once a Kani release lowers async closures, this rewrite is
dropped with the pin raised.

The one async closure that `|| async move { B }` cannot replace is the puller
of a chain over a stream, `async move || __nikaia_kept.next().await`. It is an
`AsyncFnMut` whose future borrows the closure's own state (supervisor,
2026-12-21, from #4468). In Kani mode that state moves out of the closure and
into the chain: the chain holds the stream by value and pulls it with
`.next().await` in its own async step. The steps and their order stay the
same, so it is the same chain with its state held in another place. No
closure lends out its own state, no `unsafe` is added, and no `not harnessed`
line is written. Without the switch the Rust stays the same.

### D2 — loop facts become `loop_invariant` on the unchanged `for`

In the mode, each invariant the prover used for a loop (ADR-prover-loops-v1 D4, read from
`nikaia.proofs` or from the walk that made it) becomes a
`#[kani::loop_invariant(…)]` on that loop, in the loop's own variables. The
loop keeps the form every build emits (`for k in 0..n as i64`, `for x in
xs.iter()`); the mode rewrites no loop, with the one exception below.

**Amendment (supervisor, 2026-12-19, from #4029).** CBMC 6.11's
goto-instrument inlines every call of a function that has a contracted loop
before it builds the loop graph, and runs out of memory when the function
also calls large code (a `BTreeMap`). There the mode may wrap the loop in a
closure that takes the names the loop changes as its own locals and hands
them back: `(a, b) = (|| { let mut a = a; let mut b = b; LOOP; (a, b) })();`.
The loop inside keeps its form and its invariant; this assumes nothing (D4):
a weakened invariant still fails. Only a loop whose body has no `return`, no
`?`, no break to an outer label and no pause, and whose changed names (the
walk's changed roots) are all `let mut` locals, is wrapped; every other loop
keeps today's form. Without the switch nothing changes (D1).

### D3 — function facts become contracts, frames become `modifies`

A function's facts from its callers (ADR-prover-found-facts-v1 D11) become
`#[kani::requires(…)]`; what the prover proved of its result becomes
`#[kani::ensures(…)]`; its derived frame (ADR-prover-found-facts-v1 D12) becomes
`#[kani::modifies(…)]` on the function and `#[kani::loop_modifies(…)]` on each
loop. A call is replaced by its contract only where Kani has proved that
contract (`stub_verified`).

### D4 — a fact is an obligation, never an assumption

Every fact the prover proved is written as something Kani must prove: an
invariant, an `ensures`, the `requires` of a callee at its call. Only two
things are assumed: the axioms of the language (ADR-prover-walk-v1 D11, D13, D14) and a
function's own `requires` inside its harness. No `kani::assume` stands for a
fact the prover found.

**Amendment (supervisor, 2026-12-20, from #4167 and #4210).** Neither Kani
0.68.0 nor Kani main compiles a std `thread_local!` whose value has a
destructor: registering it reaches `catch_unwind`. A harness never ends a
thread, so such a destructor is code no harness runs. Under `cfg(kani)` the
runtime's thread-locals are declared without their destructor (`impl Drop` under
`cfg(not(kani))`); everything a harness does run (the spare cache of
task-block's `SPARE`, the thread heap of `OWNER`) stays as it is. This removes
no obligation and assumes no fact. It narrows what Kani checks by what happens
at a thread's end, and the run names that limit, as D5 names an unwound loop.

**Amendment 2 (supervisor, 2026-12-20, from #4209 and #4293).** In contract
mode (`proof_for_contract`) Kani 0.68.0 gives every static an arbitrary start
value (`--nondet-static-exclude`). That includes task-block's `CURRENT` and
`QUICK`, which are then in states that no thread of any program reaches and
that break task-block's invariant, so a free inside a contracted function
never finishes. Each generated contract harness therefore first calls one
`cfg(kani)` entry of task-block that sets the runtime's thread-locals to a
thread's start values. This is an assignment, not a `kani::assume`. A plain
`kani::proof` harness already starts in this state. It narrows a contract's
check to callers on a fresh thread runtime, and the run names that limit
("runtime state: thread start"), as it names the thread-end clean-up above.
Statics of the program itself keep Kani's arbitrary start. A check that
covers every reachable runtime state (an arbitrary state built through
task-block's own entries) is later work, not a reason to wait.

**Amendment 3 (supervisor, 2026-12-20, from #2732).** CBMC tracks the bytes
of a heap object only up to 64 elements (`--max-field-sensitivity-array-size`).
task-block carves every allocation out of a 64 KiB segment, so no read from a
map folds, and every loop over the table unrolls to its bound. Worse for this
ADR's purpose: CBMC sees an access past the end of a block as an access inside
its segment, so it cannot report it. Under `cfg(kani)`, task-block therefore
hands out each allocation as an object of its own, through the platform
allocator. Each one has its exact size, and the free path stays the same.
Raising the limit is refused: one 64 KiB object alone took 331 s.
This narrows what a program's harness checks by the segment carving itself.
task-block's own harnesses and its Miri tests keep checking the carving
(ADR-platform-layer-v1), and the run names the limit ("allocator: one object
per allocation"). The program's bounds, the ones the prover removes, are
checked more strictly than before.

**Amendment 4 (supervisor, 2026-12-20, from #4328).** Amendment 3 refused a
raised limit for the cost of one segment-sized object, not for a limit sized
to small objects. A harness puts no block in place, so its allocations already
come from the platform allocator, which Kani models as one object each. A
small map table is still over 64 elements: the table for one entry is 96
bytes. `nikaia build --kani` and the Kani run therefore pass a raised
`--max-field-sensitivity-array-size`. The limit only says how precisely CBMC
tracks an object, and below or above it the verdict is the same: it changes
the cost, not what is checked, so nothing is assumed (D4). The value is the
smallest power of two that lets the lane's harnesses end within the run's
limit: 1024, since a `lock::Crossing` is 512 bytes (520 with a `String`). The
bare map probe ends at 128 in 27 s and at 1024 in 35 s. Amendment 3 stands: it covers code
that runs inside a block, where a segment is far over any such limit and an
access past the end of a block would stay unseen.

**Amendment 5 (supervisor, 2026-12-21, from #4467 and #4475).** A harness
that touches the std runtime reaches the drop glue of its worker threads.
`Threads.running` is a `Vec<std::thread::JoinHandle<()>>` (rt/worker.rs).
Dropping one runs Rust std's own `catch_unwind` in `impl Drop for Packet`, and
kani-compiler 0.68 panics there (intrinsics.rs:243; upstream Kani knows this
as model-checking/kani#267 and #5287, so no new upstream issue is filed). Kani
does not model OS threads, and a harness runs on one thread. Under
`cfg(kani)` the runtime therefore keeps no `JoinHandle` and starts no OS
thread. Like the thread-locals of amendment 1, it is the platform layer's
`cfg(kani)` arm (ADR-platform-layer-v1), with no decision in it. Every task
still runs, polled on the harness's thread, so nothing is assumed and the code
in task blocks is still checked (D6 amendment 2). The workers' thread handling
is platform code and stays outside the check, as amendment 1 already says for
thread-locals. Without `cfg(kani)` the Rust stays the same (D1). Once a Kani
release compiles std's `catch_unwind`, this arm is dropped with the pin
raised.

**Amendment 6 (supervisor, 2026-12-21, from #4494).** A task gate reads the
clock (`Instant::now` in task/gate.rs: a task's start and end, the next
time to ask again), and Kani 0.68 has no model of `clock_gettime`. Under
`cfg(kani)` the clock is therefore the platform layer's arm
(ADR-platform-layer-v1): one primitive, `rt::now()`, hands back a moment of
the runtime's own `Moment` type, which is `std::time::Instant` without
`cfg(kani)` (D1: the Rust stays the same) and under it a count of
nanoseconds kept per thread. Each read adds an arbitrary non-negative step
(`kani::any`) to the last value, so time never runs backwards, as `Instant`
promises, and every other value is open. That is an over-approximation, not
an assumption: the gate is checked for every pace of the clock a real
machine could show, which includes the real one. `Moment` offers only what
the gate uses of `Instant` (`duration_since`, comparison, adding a
`Duration`), and the gate's code names `Moment` and `rt::now()` in every
build. A step is bounded only by `u64` overflow, which the arm rules out by
saturating; a gate whose decision needs a particular pace is a finding, not
something this arm hides.

**Amendment 7 (supervisor, 2026-12-21, from #4495 and #4511).** A harness
that prints reaches stdout's buffer and its platform calls, and none of them
gives a verdict under Kani 0.68: CBMC's simplifier overflows its stack on the
copy that grows the 64 KiB buffer (`OUT_SIZE`, `Room::grown_to` from
`Buf::spill` in io.rs), and the calls after it (`isatty` in
`by_line_decided`, `fcntl` in `stdout_file`, then `write`) are foreign
functions Kani does not model. Under `cfg(kani)` stdout therefore takes three
platform arms (ADR-platform-layer-v1), each with no decision in it:

* `OUT_SIZE` is 1024. The size of the buffer is no part of any contract
  (D5 amendment 1 bounds what a harness unwinds, not what a program
  writes); only when bytes reach the descriptor changes, and every split of
  the output into writes is one a real machine may also show. Amendment 3
  already refused a 64 KiB object as too costly.
* Whether stdout is a terminal is `kani::any()`. Both answers are open, so
  line buffering and block buffering are each checked: an
  over-approximation, as amendment 6 is for the clock.
* The descriptor copy and the write are one primitive whose result is
  arbitrary: all of the bytes written, a part of them (the count is any
  value up to the length), or an `io::Error`. The caller's handling of each
  is checked; none of them is assumed away.

Without `cfg(kani)` io.rs is unchanged (D1). A verdict that needs a
particular answer of these arms is a finding, not something the arm hides.

**Amendment 8 (supervisor, 2026-12-21, from #4511).** Amendment 7's third
arm, built at the descriptor's `write_vectored`, still gives no verdict under
8 GB: CBMC runs out of memory on `Fd::write`'s retry loop (`write_vectored`,
`IoSlice::advance_slices` and the sum over the pieces, unwound to the bound
of D5 amendment 1) and on the drop of a `Custom` `io::Error`. That loop is
`std`'s runtime, not emitted code, and Kani is here for the proofs of the
emitted code. Under `cfg(kani)` the primitive therefore sits at `Fd::write`
itself: its result is arbitrary between `Ok(())`, all pieces written, and an
`io::Error` of a simple kind (`ErrorKind::Other.into()`, no `Custom` payload).
The caller's handling of both is checked; a partial write is no longer a
case the harness sees, because the retry loop that turns it into one of the
two is not checked. Without `cfg(kani)` `Fd::write` is unchanged (D1). If the
simple error still costs a verdict, that is a D8 finding with its
measurement, not a narrower arm.

A platform arm under `cfg(kani)` is decided after a probe has been measured
with it, not before: amendment 7 was decided unmeasured and did not verify.

**Amendment 9 (supervisor, 2026-12-21, from #4521).** Amendment 8's arm,
built, still gives no verdict: the drop of even a simple `io::Error` runs
CBMC out of memory (196 s, recursion through `CustomOwner::drop` and
`drop_glue::<std::io::Error>`), while the same probe with the arm cut to
`Ok(())` verifies (284 s). The cost is `io::Error` itself: its bit-packed
representation hides the kind in the bits of a pointer, so CBMC cannot rule
out the `Custom` branch for any `io::Error` it did not see built, and every
`io::Error` in a checked path costs the verdict. Under `cfg(kani)` standard
output's write failure is therefore not an `io::Error`: `io.rs` names the
write error's type once (`not(kani)`: `std::io::Error`, unchanged, D1;
`kani`: a plain struct with the same uses the buffer code makes of it, its
`Display` and a constructor for a message, no payload behind a pointer), and
`Fd::write`'s arm stays arbitrary between `Ok(())` and that error. The
caller's handling of a failed write is still checked (amendment 8 holds); only
the platform's error representation changes, so this is a platform arm per
ADR-platform-layer-v1 with no decision in it. It is measured on the probe of
#4521 on a scratch copy before it is committed; if it does not verify, that is
again a D8 finding with its measurement.

**Amendment 10 (supervisor, 2026-12-21, from #4537 and #4558).** Two probes
stop on the same cost. `Waiting::pump_due` (gate.rs) takes the woken ids out of
a `std::sync::Mutex`, and CBMC runs out of memory in Rust std's futex lock
(#4537). Standard output's `fd()` (io.rs) waits on the `FD_FREE` `Condvar`,
whose futex wait reads the clock through `Timespec::now` and builds an
`io::Error` with `last_os_error` (#4558), the cost amendment 9 removed
from the write path. Under `cfg(kani)` no OS thread runs (amendment 5), so
no lock is ever contended and no wait can be woken by another thread. Under
`cfg(kani)` the runtime's own locks are therefore a single-threaded type. A
module of `nikaia_std` names `Mutex`, its guard and `Condvar` once
(`not(kani)`: Rust std's types, unchanged, D1). `kani` gets a cell with a
borrow flag and the same `lock` surface; locking a held lock is a failed
check, as the borrow flag says it. Its `Condvar` wait is a failed check too,
since on one thread it would never return. Every runtime `Mutex` and `Condvar`
of `nikaia_std` that a harness reaches goes through that module, not only
the two named here. `Locked[T]`'s shapes (ADR-281, lock.rs) are language
values and keep their own arms. This is a platform arm per
ADR-platform-layer-v1 with no decision in it: what runs inside the lock is
still checked. It is measured on the probes of #4512 and #4521 on a scratch
copy before it is committed. If the probe of #4521 still gives no verdict
once the lock is single-threaded, the process-failure report is the next
measured cut, and that is again a D8 finding with its measurement. That
report is `print_error`'s `format!`, `out_ended`'s `eprintln!` of the
thrown error's `Debug` and `process::exit`.

**Amendment 11 (supervisor, 2026-12-21, from #4560 and #4561).** With the
locks single-threaded (cf6eea488), both probes still run CBMC out of memory,
each on a new cost from Rust std. Two more platform arms follow amendment 10's
rule, and each is measured before it is committed:

1. **A thrown error carries no trace under `cfg(kani)`.** `Thrown`'s
   `trace: Option<Backtrace>` (error.rs) brings in the drop glue of
   `std::backtrace`'s frames and symbols (#4561, 747 s), although Kani never
   captures a trace. Under `cfg(kani)` the field's type is an empty type with
   the same uses, so no trace is printed. `NIKAIA_TRACE` is an output switch,
   not a property the check needs. `not(kani)` is unchanged (D1).
2. **The gate's due ids are sorted by a plain insertion sort under
   `cfg(kani)`.** `pump_due` (task/gate.rs) sorts and dedups a `Vec<u64>`, and
   `slice::sort_unstable`'s smallsort, quicksort and heapsort paths cost the
   verdict (#4560, 1508 s). For `u64` an insertion sort gives the same order,
   and stability does not matter between equal integers. Under `cfg(kani)` the
   arm is that loop followed by `dedup`; `not(kani)` keeps `sort_unstable`
   (D1). The loop is unwound to the run's bound (D5).

If a probe still runs out of memory after these arms, the cost it names next
is again a D8 finding with its measurement. The next suspect already named for
#4561 is the buffer's `memchr` and `Vec` growth in `Buf::spill`.

### D5 — a loop Kani's contracts do not cover is unwound and reported

A loop over a form outside Kani's list (a map's `values_mut()`,
`nikaia_std::par::listed`, an iterator of `nikaia_std`'s own) gets no
contract; Kani unwinds it to the run's bound, and the run reports each such
loop by file and line as checked to a bound, not by contract.

**Amendment 1 (supervisor, 2026-12-20, from #4358).** The run's bound is 17.
Every map read goes through `std`'s group load, whose lane operations are
loops of 16 turns (`simd::Fixed<u8, 16>`, built with `std::array::from_fn`),
and Kani needs one turn past a loop's end to show that the loop ended. A
lower bound fails every harness that reads a map, with an unwinding
assertion rather than a verdict. The bound costs more only where a loop's
trip count is chosen by Kani; a loop with a fixed count unrolls only as far
as it runs. Rewriting `std`'s lane loops under `cfg(kani)` so that they stay
under a lower bound is refused: Kani would then check other code than the
code that ships. A wider lane type in `std` raises the bound with it.

### D6 — harnesses are generated under `cfg(kani)`

In the mode, the emitter writes a `#[kani::proof_for_contract(f)]` harness for
each function with a contract whose parameters Kani can choose (`kani::any()`
for integers and `bool`, a `Vec` up to the run's bound), and the crate's
`#![cfg_attr(kani, feature(stmt_expr_attributes, proc_macro_hygiene))]`. A
function it cannot write a harness for is reported, as in D5. Everything the
mode adds sits under `cfg(kani)` or `cfg_attr(kani, …)`, so a crate emitted in
the mode still builds with `cargo build`.

**Amendment 1 (supervisor, 2026-12-20, from #4359).** A contracted function
with no frame (no `kani::modifies`, D3) gets a plain `#[kani::proof]` harness
instead of `proof_for_contract`. The harness assumes the function's `requires`
with `kani::assume`, which is the one assumption D4 allows inside its own
harness, calls the function, and asserts each `ensures` on the result. Kani
0.68.0 checks a contract harness through CBMC's `--dfcc` instrumentation even
where there is no write set to check, and for a function whose body builds a
map that instrumentation alone runs CBMC past 8 GB in every variant measured
(with and without the `requires`, with an explicit `modifies`, with the
statics reset). The plain harness of the same function proves in 60 s with
941 MB. Such a function is not taken by `kani::stub_verified` at its callers,
because Kani stubs only a contract proved by `proof_for_contract`; its callers'
harnesses run its body. That costs time, not obligations: every fact is still
proved where it was before. A function with a frame keeps
`proof_for_contract`, which is what checks the frame.

**Amendment 2 (supervisor, 2026-12-20, from #4328).** D4 amendment 3 hands
out one object per allocation inside a task block, but no harness so far
entered a block, so the code it covers was not checked. A harness of a
function that runs inside a block therefore enters one, the way a task does:
under `cfg(kani)` it makes a fresh block and enters it through task-block's
own entry (`task_block::enter`) before it calls the function, and leaves it
after the `ensures` are asserted. Entering a block is an assignment of the
runtime's state, not a `kani::assume`, so it adds no obligation (D4). An
`async fn` gets the same harness; it polls the future inside the block with a
waker that does nothing, at most the run's bound times (D5 amendment 1). A
future that is ready by then is checked like a sync function: its `ensures`
are asserted on the value. One that is still pending is reported by file and
line as checked to a bound, as a loop is in D5. The harness does not call the
runtime's `block_on`: its I/O thread, park and clock are outside what Kani
models, and a harness that needs them is reported the same way. D7's run
takes these harnesses with the sync ones.

**Amendment 3 (from #4415, 2026-12-20).** kani-compiler 0.68 cannot
compile rayon: `std::panic::catch_unwind`, which rayon's `join` calls,
stops it at its own assertion (`intrinsics.rs:243`, the intrinsic's result
type), and every step that ends a rayon walk starts the global pool's
threads, which Kani does not model either. So the Kani mode writes a
`par_iter()` or `par_pieces` walk as the list's own walk, the lowering of a
target without threads (ADR-235 D1, ADR-372 D7): the same elements, in
order, one after another. An element that places in a block still runs in
its piece's block through `par::in_block`, the way a task runs; under
`cfg(kani)` its panic is Kani's failed check (`rt::caught`, D4). A walk
means the same at both settings (ADR-235), so this narrows what is checked,
the interleaving of the elements, not what the walk computes. The run names
it once, as it names the allocator (D4 amendment 3): `par: sequential
(ADR-proof-kani-v1 D6 amendment 3)`.

### D7 — on `main`: the suite at `keep` once a day, Kani once a week

*Changed by the owner (2026-12-11): once a day when `main` moved, not on each
commit `main` is moved to; and the first leg builds the programs at `keep`
(ADR-prover-checks-v2 D14) instead of with Rust's debug assertions, since a
property of Nikaia does not hang on a flag of Rust.*

*Changed by the owner (2026-12-24): Kani once a week, no longer every day
after the first leg; the first leg stays daily. Kani over all programs took 34
machine hours (2026-12-22), on the jobs the packages' CI also needs.*

Two workflows run on `main`'s tip and on demand, beside and never in front of
the CI that moves `main`. Neither a push nor `promote` starts them. Each runs
only when `main` moved since the commit it last tested itself; for Kani that
is the last run in which every shard ran to its end.

1. **Proofs checked**, once a day (`.github/workflows/main-checks.yml`): the
   suite, with the programs of `tests/compiler`
   built at `proven-bounds-checks:keep,proven-overflow-checks:keep`, where every
   check the walk proved runs and one that fails names the proof
   (ADR-prover-checks-v2 D14). ADR-002 D5 stands: no run turns debug
   assertions on.
2. **Kani**, once a week, in the night to Monday at one (owner,
   2027-01-02; `.github/workflows/kani.yml`): all the tests' emitted crates in
   the Kani mode, checked with
   `cargo kani -Z function-contracts -Z loop-contracts` on a pinned Kani
   release of at least 0.68.

The CI on `develop` stays as it is. Kani's nightly toolchain checks and
builds nothing that ships (ADR-001 D1, as Miri does).

#### Amendment 1 (owner's direction, 2026-12-21): the compiler is the measure

The owner measures the mode on the compiler, not on the tests: how many of
the facts the prover proved in our own compiler Kani confirms. Three changes
follow.

1. **The compiler's lowering has the mode.** `lower-std` takes the same
   switch as `nikaia test --kani` (D1). It writes the compiler's, `std`'s
   and the driver's lowered crates, with D2's invariants, D3's contracts and
   D6's harnesses, into a directory of its own, never into the tree's
   `lowered/`. Without the switch the lowered files stay byte-identical (D1).
   What the compiler uses that Kani cannot build (`par_iter`, rayon) takes
   D6 amendment 3's sequential arm under `cfg(kani)`.
2. **A third leg in the `main` run.** After the tests' leg, the run checks
   the compiler's Kani crates, harness by harness. A harness ends in one of
   five counts: *confirmed* (Kani verifies it), *refuted* (Kani shows a
   counterexample; D8), *not built* (the crate or harness does not compile;
   a defect of the mode), *aborted* (out of memory or out of time; a D8
   cost finding), or the function has *no harness* (a proved fact the mode
   writes no harness for). The run prints the five counts and the share
   confirmed of all proved facts. That share is the figure the lane reports.
3. **Each harness has a time cap**, as it has a memory cap (`tools/kani.nika`).
   A harness past the cap is *aborted*, named, and the run goes on. One
   harness that never ends must not take a shard's runner down with it (the
   2026-12-21 run lost 11 of 16 shards to the job timeout this way). The cap
   is set in `tools/kani.nika` and applies to both legs.

### D8 — what fails is a prover defect

A failed invariant, contract or proved check (ADR-prover-checks-v2 D14) in
these runs is a defect of the
prover (a fact it should not have proved) or of the mode (a fact written
wrong), filed as a bug with the program, the fact and Kani's or the
assertion's message. A failure is never answered by taking the fact out of the
mode.

## 5. Consequences

* A wrong proof now has two ways to be found besides a test that crashes: the
  debug-assertions leg on every path the suite takes, and Kani on every input
  up to its bound or, where the contracts hold, every input.
* The emitter grows a second output for the same tree. It is paid for only in
  the mode; the byte-identical test of D1 keeps it out of every other build.
* The main-only run takes time and disk on its own runner; nothing waits on it.
* The mode depends on unstable Kani features. A Kani release that breaks it
  breaks the main-only run, never a build or the `develop` CI.
* Not every loop is covered by contract (D5); the run says which.
* The work, in order:
  * Kani loop contracts on our emitted Rust: a probe by hand (#2720)
  * Kani mode in the emitter: the switch, harnesses and a byte-identical guard (#2721)
  * Kani mode: loop invariants from the prover (#2724)
  * Kani mode: function contracts and frames from the prover (#2725)
  * The suite with debug assertions on, on `main` (#2726)
  * Kani over the tests' emitted crates, on `main` (#2727)

## 6. What this does not decide

* Contracts for `nikaia_std`'s own iterators (a `KaniIter` under `cfg(kani)`):
  it would be new Rust in `std`, asked when D5's report shows how many loops
  it would cover.
* Whether the Kani leg moves into the `develop` CI: asked once the main-only
  run has a record of its time and its findings.
* A Kani mode for user programs (`nikaia check --kani` outside the suite):
  asked after the main-only run.
