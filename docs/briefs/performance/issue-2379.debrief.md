1. **What cost the most:** the run was short, about 15 turns and under $1. The cost went into working out that the decided option conflicts with ADR-327 D15/D9. That meant reading `Counting`, `take_over` and `hand_over` in `task-block`, and the budget tests.
2. **What I had to look up:** ADR-327 D9/D10/D15 (every task has a budget). That `Counting` now wraps `Classes` (#3298) and no longer the system allocator. Where `take_over`/`hand_over` are called (`block.rs`, `channel.rs`, `lock.rs`). Where `counts_heap` is set (`project.rs`, `run_fast.rs`, `main.rs`). The issue could have named all of these.
3. **Checks run:** greps and file reads only. No build, no probe, no test, so nothing was wasted. I skipped the issue's callgrind figure because it predates #3298 and could no longer apply.
4. **One change that would have saved the most:** the driver could check an issue's *Decided* section against the ADRs it touches before queueing it. builder.md could also say: "a decision older than a later commit that changed the same code (`git log -S` on the named symbol) is read against that commit first".
5. **What the issue lacked:**
   - `wrong I7`: it says the program runs on "system allocator + Counting", but since #3298 `Counting` wraps `Classes`.
   - `broke I3`: "a task budget" is not something a call closure can reach, because every task has one by ADR-327 D15.
   - `rules-gap`: a decision that drops runtime accounting does not have to name the ADR clause it amends (here ADR-327 D9).
   - `knowledge: Core | the hand-over bookkeeping (take_over/hand_over/leftover) only balances when Counting counts the frees`.
6. **Traps the next builder will meet:**
   - Fact: Core | `task_block::Counting` wraps `Classes` (#3298, a size-class allocator), not `System`, so "the system allocator" in older issues means `Classes` plus counting today.
   - Fact: Core | ADR-327 D15 gives every task a budget (`Block::with_budget(program())`), so "a program that sets a budget" is every program unless an `admission:` strategy is meant.
7. **For the next builder in this area (topic: Measuring / allocator):**
   - Fact: Measuring | the allocator choice is `emit_program.nika` (`EMIT_PROGRAM_COUNTING_HEAP`, the `skip-free-at-exit` allocator), `project.rs` sets `counts_heap` (lines ~5043, 5794), `run_fast.rs:103` blanks it for the bundle, and `main.rs` installs it in the compiler. Read 2026-12-20 at 0f9e45e8f.
   - Fact: Measuring | the issue's figures (4,439,441,817 Ir system vs 4,608,631,081 Ir Counting) predate #3298 and must be measured again against `Classes`. Not measured this run.
