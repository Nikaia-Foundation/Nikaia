# ADR-wait-order-v1: Tasks Cannot Wait on Each Other in a Circle - the Compiler Infers an Order of Wait Points and Refuses a Program Without One, with `try_send` and a One-Shot Reply Slot as the Ways Out

**Status:** Accepted
**Date:** December 9, 2026 (owner, decided with the supervisor on [#3527](https://github.com/Nikaia-Foundation/Nikaia/issues/3527)); D5 and the crawler row of D9 corrected December 13, 2026 ([#3702](https://github.com/Nikaia-Foundation/Nikaia/issues/3702))
**Answers:** [#3527](https://github.com/Nikaia-Foundation/Nikaia/issues/3527), in part - how a program whose tasks talk over channels and joins is kept from hanging in a wait cycle. The other hang sources of #3527 (I/O or a timer that never comes, a loop without a pause point, a stepper never ticked, the visibility of a partial deadlock) are not decided here (section 6).
**Supersedes / Related:**
Part II 12.3 (the lock order, `access_all`: the same idea for locks, and the model for this one);
Part II 12.5 (channels are bounded, `send` pauses, `recv` returns `T?`);
[ADR-async-v7](adr-async-v7.md) (tasks, groups, `join`, `async(race)`; `select` deprecated, `NK2126`);
[ADR-stream-buffers-v1](adr-stream-buffers-v1.md) D2 (a channel whose receiver is the task that sends on it is refused: the smallest case of this rule, kept);
[ADR-touch-kinds-v1](adr-touch-kinds-v1.md) (the function summaries this rule adds a column to);
[ADR-steps-v1](adr-steps-v1.md) (`tick` is not a wait);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (the two Rust parts: `try_send` and the reply slot)

## 1. Question

Two probes hang today, with no error and no message:

```nika
// a cycle: each task waits for the other before it sends
let (tx_a, rx_a) = channel::bounded[i64](1)
let (tx_b, rx_b) = channel::bounded[i64](1)
let t = async(detached) fn { let x = rx_a.recv() ?? return 0; tx_b.send(x); return x }
let y = rx_b.recv() ?? return
tx_a.send(y)
```

```nika
// a diamond: two channels, read in one order, filled in the other
let (tx_b, rx_b) = channel::bounded[i64](1)
let (tx_c, rx_c) = channel::bounded[i64](1)
let d = async(detached) fn {
    let x = rx_b.recv() ?? return 0
    let y = rx_c.recv() ?? return 0
    let z = rx_c.recv() ?? return 0
    return x + y + z
}
tx_c.send(1)
tx_c.send(2)        // waits: rx_c is full, d waits on rx_b
tx_b.send(3)
```

A runtime that notices the hang can only end the program with an error, and
runtime errors are what this language avoids (owner, 2026-12-09: compile time
only). The question is which rule, checked by the compiler, keeps every wait
cycle out, and what a programmer writes when the rule refuses a program that
is natural for them.

## 2. How others do it

| Language / model | What keeps wait cycles out | Checked | What it refuses or misses |
|---|---|---|---|
| occam, Welch/Martin client-server rules | each process is client or server per channel; no client-server cycle | by design rules, proven | needs the roles written down |
| Caires/Pfenning, Wadler CP (session types) | the process graph is a tree | by the type system | every cycle, including safe ones |
| Kobayashi, Padovani (levels, priorities) | every wait point has a level; a process waits only below what it owes | by a type system, inferred | programs whose safety hangs on counts |
| StreamIt | split-join with fixed rates | by the compiler | everything outside its stream graph |
| Go | the runtime notices when *all* goroutines sleep | at run time, global only | partial deadlocks; the crawler that feeds its own queue |
| Erlang `gen_server` | convention: no mutual calls | not checked | a mutual call hangs until a timeout |
| Pony | no blocking at all | by design | waiting itself |
| tokio | `oneshot` for replies | not checked | cycles of `send(...).await` |

The level idea of Kobayashi and Padovani is the base of this ADR: it is the
lock order of Part II 12.3 carried over to channels, and it can be inferred.

## 3. Options, weighed

| Option | For | Against |
|---|---|---|
| A. Detect at run time and fail | catches everything that actually hangs | a runtime error, and only after it happened; partial deadlocks are invisible |
| B. Tree topology (session types) | simple to state | refuses every pipeline with a collector, every pool with a result channel |
| C. Written roles (occam) | proven | annotations on every channel |
| **D. An inferred order of wait points** | no annotations; allows pipelines, pools, request/reply, event loops; refuses exactly the cycles and what depends on counts | a new check with function summaries; a few natural programs need a way out (D9) |

D is taken.

## 4. Decision

### D1 - Every wait point has a place in one order the compiler infers; a task waits only below everything it still owes

A **wait point** is a place where a task stops until another task does
something: `recv` (and `for x in rx`), `send` on a full channel, `join`, the
end of a group (it joins its tasks), and waiting on a reply slot (D4). An
**obligation** is something a task can still do that another task may be
waiting for (D2).

At each wait point *W* the task has a set *O* of obligations. The rule:

> **Every obligation in *O* is above *W*** (except the one pair of D2).

The compiler infers an order that satisfies this at every wait point of the
program; no programmer writes it. Where no order exists the program is refused
with `NK2720`, which shows the cycle (D8).

Why it is enough: in a hang, every task of the cycle waits on something that
another task of the cycle owes. Following the cycle, each step goes from an
obligation down to a wait point strictly below it - so the cycle would come
back to its start strictly lower than itself. No cycle, no hang.

### D2 - The nodes of the order, and what a task owes

**Nodes** are static, one per:

* channel creation site and **direction**: *data(c)* (a value to receive) and
  *space(c)* (room to send into);
* task start site: *end(t)* (what `join` and a group end wait on);
* reply slot creation site: *reply(r)* (D4).

**Obligations** at a program point are the ends alive in the task there,
found by the move tracking the compiler already has (D7):

| The task holds | It owes | Because a task waiting on it is released by |
|---|---|---|
| a `Sender` of *c* | *data(c)* | a send, or the drop of the last sender (`recv` returns `null`) |
| a `Receiver` of *c* | *space(c)* | a `recv`, or the drop of the receiver |
| itself | *end(t)*, always | its end |
| the filling end of a reply slot | *reply(r)* | the fill, or its drop (D4) |

An end is owed until it is dropped. **A channel end and a join handle are
dropped right after their last use**, not at the end of their scope, so that
dropping an end before a wait needs nothing written (the way out "drop the end
before you wait" is free where the end is not used again).

**The one exemption.** A wait on *data(c)* while owing *space(c)*, or on
*space(c)* while owing *data(c)*, is not an edge **when both are the same
channel value** (the same `bounded` call, the same iteration): a channel is
never empty and full at once, so the two can never block each other. Every
receiver waits on *data* while owing *space* of its own channel; without the
exemption no channel could be used. A wait on *X* while owing *X* itself is
never exempt; it is the self-send of ADR-stream-buffers-v1 D2.

Where the compiler cannot see that both directions are of the same value (a
list of receivers and a list of senders), the exemption does not apply. This is
what refuses the diamond when its two channels come from one loop.

### D3 - Channels and tasks made in a loop, or recursively, are indexed; what cannot be indexed collapses

A creation site inside a loop makes one node per iteration. The compiler
indexes it **relative to the iteration** where the structure is visible:

* an end made in iteration *k* and used by the task started in iteration *k*
  is node *c[k]*;
* an end carried from iteration *k−1* (a `let mut prev` handed to the next
  task) is node *c[k−1]*;
* the order may use the index: *data(c[k]) above data(c[k−1])* is the order of
  a pipeline built in a loop.

Any other use of an end made in a loop (one taken out of a list, the first one
handed to the last task) **collapses** the site to one node for all
iterations. A ring built in a loop closes over the first channel, collapses,
and is refused (D9). A pool of workers that share one channel made outside the
loop has no indexing to do.

Tasks started recursively from the same site (divide and conquer) are indexed
by start depth: a task joins only tasks one level deeper, so *end(t, d)* above
*end(t, d+1)* is always an order. A join handle that is moved into another
task loses its depth and collapses to the site.

Collapsing never accepts what the indexed form refuses; it only refuses more.

### D4 - A one-shot reply slot for request and reply

```nika
let (slot, answer) = channel::reply[i64]()
requests.send(Request { key: 7, reply: slot })   // the slot travels with the request
let v = answer.wait()                             // i64?: null if the server dropped it unfilled
```

* `channel::reply[T]()` returns the filling end `channel::Reply[T]` and the
  waiting end `channel::Answer[T]`.
* `slot.fill(v)` takes the slot and **never waits**. A slot dropped unfilled
  wakes the waiting end with `null`.
* `answer.wait() -> T?` is a wait point on *reply(r)*.
* The filling end is **the only end that may travel inside a channel's
  value** (D7). The server that receives it owes *reply(r)* for every slot site
  that can flow into that channel (a union, found by the move tracking).

A server that answers without calling anyone owes nothing below its requests;
servers that call servers are allowed as long as the calls do not go round
(server A calls B, B calls A is refused). The client owes *data(requests)*
while it waits on *reply(r)*, which orders *data(requests)* above *reply(r)*.

### D5 - `try_send`: a send that never waits

```nika
match tx.try_send(v) {
    channel::TrySend.Sent => ...,
    channel::TrySend.Full(v) => ...,      // the value comes back
    channel::TrySend.Closed(v) => ...,    // no receiver left
}
```

`try_send` is not a wait point and adds no edge. It is the way out of a
cycle through room to send: Part II 12.5 refuses unbounded channels, so the one
edge of a ring uses `try_send` and decides itself what to do with a value that
does not fit (keep it in a local list, drop it, count it).

It is **not** the way out of a task that feeds its own queue (cleanup lane,
2026-12-13, #3702). Such a task waits on *data(c)* while it holds a sender of
*c*, so it owes *data(c)* itself: when the queue runs empty it waits for a send
only it could make, and it hangs, whether that send would have been `send` or
`try_send`. A `Sender` used only by `try_send` still owes *data(c)* (D2: a
waiting receiver is released by a send, and a `try_send` is a send). The ways
out are those of D8: one task keeps its frontier in a local list instead of a
channel; many workers send what they find to one collector, which keeps the
frontier, holds the only sender of the jobs channel and drops it when the
frontier is empty and no job is out (the worker pool of D9).

### D6 - A race waits on all its arms; one ordered arm is enough

`async(race)` over wait points (it replaces `select`, `NK2126`) stops the task
until one arm is ready. It is a hang only if every arm is. The race therefore
contributes the edges of **one arm**: the compiler takes the first arm, in
written order, for which the program still has an order, and refuses the race
with `NK2722` when no arm has one. An event loop that races two receivers is
allowed as soon as one of them is below everything the loop owes.

### D7 - Ends move only when a task starts; they never travel through a channel

A `Sender`, a `Receiver` or a join handle reaches a task as a capture, an
argument or a field of a struct handed to it at the start. Sending one through
a channel is refused with `NK2721` (the receiving side could not know which
node it owes). The filling end of a reply slot is the exception of D4. Passing
`channel::Sender[T]` to a function is unchanged: the function's summary (D10)
speaks of its parameters.

### D8 - The message shows the cycle and the ways out

`NK2720` lists the cycle as the wait points and obligations that form it, each
with its line: *task `d` waits on `rx_b` (line 7) while it holds `rx_c`; main
waits on room in `tx_c` (line 12) while it holds `tx_b`*. It then names the
ways out, those that apply first:

1. **drop the end before the wait** (move the wait after the last use, or end
   the task's use of the end earlier);
2. **merge the channels** into one channel of an enum (one channel has no
   order to get wrong);
3. **return the result through `join`** instead of a result channel;
4. **use `try_send` on one edge** (D5);
5. **start the work as a task of its own** (a producer and a collector in one
   task are two waits that block each other).

### D9 - The boundary: what the rule allows, and what it refuses

The rule refuses exactly the programs that can hang, **and the programs whose
not hanging depends on a value or a count known only at run time** (a channel
capacity large enough, a number of tokens small enough). Those are refused, not
trusted.

| Program | Result |
|---|---|
| pipeline, also built in a loop (D3) | allowed |
| worker pool: producer task → jobs → workers → results → collector | allowed |
| producer and collector in one task (sends all jobs, then reads results) | refused: it hangs when both channels fill; way out 5, or 1 with the jobs sender dropped before collecting |
| request/reply with a reply slot; servers calling servers without a cycle | allowed |
| event loop over one channel of an enum | allowed |
| results returned through `join` | allowed |
| main joins a worker while it still holds the worker's input sender | refused: the worker waits for more; way out 1 (with D2's drop after last use, only where the sender is used after the join) |
| the cycle and the diamond of section 1 | refused |
| a crawler that sends new links into its own queue | refused, `try_send` included: it hangs when the queue runs empty (D5); a local frontier, or workers reporting to a collector that holds the only sender |
| a ring or token ring | refused, whatever the number of tokens; way out 4 on one edge |

A ring with one token never hangs, but whether it hangs depends on the token
count, a value at run time. It is refused like any other such program; one
`try_send` makes it acceptable and makes the count the program's own decision.

### D10 - Function summaries carry the waits

The check is interprocedural. Each function's summary gets a column beside the
touch kinds (ADR-touch-kinds-v1): the wait points it may reach, each with the
obligations alive there, written in terms of its parameters, captures and the
ends it creates, and the obligations it hands back. A call applies the summary
at the call site. A call through `dyn` takes the union of the implementations
the program has; a lambda parameter takes the lambdas passed in. The check is
whole-program, like the lock order.

**Not wait points:** timers and I/O (they do not wait for a task; their hangs
are section 6), `tick` of a stepper (ADR-steps-v1), and lock waits (a lock is
never held over a pause, Part II 12.3, so a lock wait always ends).

### D11 - What is Rust

Two platform primitives (ADR-platform-layer-v1), in `crates/nikaia-std/src/channel.rs`,
declared in `std.contracts`: `Sender.try_send` and the reply slot
(`channel::reply`, `Reply.fill`, `Answer.wait`). Each is one queue operation
and its wake-up, with no decision in it. The check itself (nodes, summaries,
the order, the message) is a compiler feature and is written in Nikaia, beside
`crates/nikaia-std/src/compiler/buffers.nika`.

## 5. Consequences

* A program whose tasks talk only over channels, replies and joins cannot hang
  in a wait cycle; `nikaia check` says so before it runs.
* Programs that today pass and could hang are refused; each refusal carries its
  way out. The existing tests and examples that use `channel::bounded` are run
  under the check; those it refuses are rewritten with D8's ways out.
* Channel ends and join handles are dropped after their last use.
* `select` stays deprecated; `async(race)` is the one way to wait on several.
* Error codes `NK2720` (no order: a wait cycle), `NK2721` (an end sent through
  a channel), `NK2722` (a race with no ordered arm).

## 6. What this does not decide

The other hang sources of #3527 stay open there: I/O or a timer that never
answers, a loop that never reaches a pause point, a stepper that is never
ticked while its tasks wait, and how a partial hang is made visible. Nor does
it decide anything for processes that talk over pipes or sockets.

## 7. Where it is specified

* Part II 12.5: a new subsection *Wait order* (D1-D3, D6-D9), `try_send` (D5)
  and the reply slot (D4).
* Part II 12.3: a sentence that the lock order and the wait order are the same
  idea and that lock waits are not wait points.
* Part III: `NK2720`, `NK2721`, `NK2722`.
* `std.contracts`: `Sender.try_send`, `channel::TrySend`, `channel::reply`,
  `channel::Reply`, `channel::Answer`.
