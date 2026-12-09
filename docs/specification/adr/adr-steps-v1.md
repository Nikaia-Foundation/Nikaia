# ADR-steps-v1: A Program Can Run Its Tasks One Step at a Time - `task::Steps`, Started with `async(on: s)`, Moved by `s.tick()`, with a Game Clock of Its Own and the Trait `time::Clock`

**Status:** Accepted
**Date:** December 9, 2026 (owner, decided with the supervisor on [#3512](https://github.com/Nikaia-Foundation/Nikaia/issues/3512))
**Answers:** [#3512](https://github.com/Nikaia-Foundation/Nikaia/issues/3512) - how a game, a simulation or a test runs its tasks step by step under its own control (a tick), and how such tasks read a time that only the program moves
**Supersedes / Related:**
[ADR-async-v7](adr-async-v7.md) D1, D2, D4, D15 (a stepper is one more `async` option; its tasks are an ordinary group and keep every rule of it), D21 (failures of a tick are reported, never dropped), D45 (suspended for a stepper's tasks: they never go to the pool);
[ADR-313](adr-313.md) D2 (`time::sleep` stays in `std::time`, not in the prelude; so do `time::Clock` and the real clock);
[ADR-touch-kinds-v1](adr-touch-kinds-v1.md) (a read of the real clock touches `clock read`; a read of a game clock touches only the clock value);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (the one Rust part: polling a stepper's ready tasks once and reporting)

## 1. Question

A game loop, a simulation or a test wants to say *now run everything that can run, until it waits* - once per frame, once per simulated step, once per test step - and wants the tasks it started to see a time that moves only when the program says so. Today a task runs when the runtime chooses, and its only clock is the real one.

## 2. How others do it

| Language / library | Step | Time the program moves | The real clock |
|---|---|---|---|
| Kotlin coroutines test | `runCurrent()` | `advanceTimeBy`, `advanceUntilIdle` | replaced inside the test scope |
| Go `testing/synctest` | `synctest.Wait()` | a fake clock inside the bubble | replaced inside the bubble |
| Tokio | - | `time::pause`, `time::advance` | replaced runtime-wide |
| Unity | one frame | `Time.deltaTime`, `yield return null` | stays real (`Time.realtimeSinceStartup`) |

The test libraries replace the real clock; Unity keeps it real and gives the game a time of its own. Replacing the clock makes the same call mean two things in one program.

## 3. Options, weighed

1. **Nothing in `std`**: every game writes its own scheduler. Struck: the runtime already has one, and the language principles put the complexity into the toolchain.
2. **A stepper value, chosen per task by an `async` option** (taken). Whoever wants it pays for it; every other task is unchanged.
3. **A runtime-wide step mode**: struck; it changes every task, including those of libraries that never asked for it.
- **`steps.start(f)`** instead of an option: struck; a second way to start a task breaks async-v7 D1.
- **A stepper on several threads**: struck; a tick is meant to be repeatable, and order on one thread is.
- **Refusing I/O in a stepper's tasks at build time**: struck; a stepper's task may do I/O, it simply waits like any other.
- **Redirecting `time::now` and `time::sleep` inside a stepper or in `nikaia test`** (the test libraries' way): struck by the owner. The real clock stays real; the game's time is a separate value.

## 4. Decision

### D1 - The stepper is a value of `task::Steps`, and tasks are started on it by the option `on:`

```nika
let mut s = task::Steps.new()
async(on: s) enemy.walk(path)
async(on: s) spawner.run()
```

`on:` is one more option of async-v7 D15, beside `limit:`, `within:` and `admission:`. A task started `on: s` is an ordinary child of the group it is written in: async-v7 D1, D2, D4 and D21 hold for it unchanged. `s` is borrowed by every task started on it and outlives their group (async-v7 D2).

### D2 - `s.tick()` runs the stepper's ready tasks until each waits, and reports

A tick polls every task of `s` that is ready, in the order they became ready, until each one waits or ends. A task woken during the tick runs in the same tick. The tick returns a `task::TickReport`: how many tasks ran, how many ended, how many still wait, and the failures that arrived during the tick (async-v7 D21: none is dropped; they still go to the group's receiver as well). The exact fields are settled with the build.

Outside `tick` the stepper's tasks do not run.

### D3 - A stepper runs on one thread, never on the pool

The tasks of a stepper run on the thread that calls `tick`, whatever `user-pool` says; async-v7 D45 does not apply to them. Their order in a tick depends only on the program, so two runs of the same ticks give the same order.

### D4 - `task::yield()` in a stepper's task waits for the next tick

Inside a stepper's task, `task::yield()` ends the task's turn in this tick; it runs again at the next one (Unity's `yield return null`). Elsewhere `task::yield()` keeps its meaning.

### D5 - The real clock stays real

`time::now`, `time::sleep` and `within:` read and wait on real time, inside a stepper's task as everywhere. Nothing redirects them, in a stepper or in `nikaia test`.

### D6 - The game clock is a value of its own: `task::StepClock`

```nika
let clock = s.clock()
async(on: s) enemy.walk(path, clock)

fn walk(self, path: Path, clock: task::StepClock) {
    for p in path {
        self.move_to(p)
        clock.sleep(time::Duration.from_millis(500))
    }
}
```

`s.clock()` gives the stepper's clock. `clock.now()` is the game time since the stepper was made; `clock.sleep(d)` waits until the game time has moved by `d`. Only `s.advance(d)` moves it: it moves the game time by `d` and wakes the sleepers whose time has come, which run at the next tick. A task reaches the clock only as a parameter, borrowed under async-v7 D2; there is no hidden current clock. `clock.sleep` is a suspension point like `time::sleep`; `clock.now()` touches only the clock value, not `clock read`.

### D7 - The trait `time::Clock` covers both clocks

```nika
trait time::Clock {
    fn now(self) -> time::Duration
    fn sleep(self, span: time::Duration)
}
```

The real clock (`time::Real`, a value without fields) and `task::StepClock` implement it, so code that only needs *a* clock takes `c: impl time::Clock` and runs in a game and outside one. `now` returns the span since the clock's origin, not a `time::Instant`, so a reading of one clock is never compared with a reading of the other by mistake. `time::now()` keeps returning a `time::Instant`.

### D8 - A group ends with its stepper tasks still waiting: it ticks them to the end

Where a group reaches its end while tasks it started `on: s` still wait, the end ticks `s` until they have ended, moving the game clock each time straight to the next sleeper's time. A group thus never ends with a child left behind (async-v7 D2), and a test needs no tick loop to finish. (Supervisor's rule, chosen with the decision; the owner may change it.)

### D9 - What is Rust

Only the platform primitive is Rust (ADR-platform-layer-v1, and the async lane's exception, #1214): poll the stepper's ready tasks once on the calling thread and report the counts and failures. `task::Steps`, `task::StepClock`, `time::Clock`, `time::Real`, `advance` and the group-end rule are Nikaia (`src/task.nika`, the time `.nika`).

## 5. Consequences

* A game writes `s.advance(dt); s.tick()` once per frame and starts its behaviours with `async(on: s)`.
* A test of timed code passes a `task::StepClock` and moves it, with no real waiting and the same order every run.
* Library code written against `time::Clock` serves both.
* `std.contracts` gains `task::Steps`, `task::TickReport`, `task::StepClock`, `time::Clock`, `time::Real`; the parser and checker gain the option `on:`.

## 6. What this does not decide

* The exact fields of `task::TickReport`.
* A stepper that is driven by a real-time frame rate on its own (a program writes the loop).
* Whether `nikaia test` offers a helper around a stepper.

## 7. Where it is specified

Part II, the `async` options and `task::yield()` (`20-nikaia-advance.md`), and `std.contracts`, with the build of this record.
