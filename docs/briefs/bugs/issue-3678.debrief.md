1. **Most time:** the build cycle (lower-std, build, lower-std) at about 10 minutes, then the related tests and pre-push with expectations. On turns, the most went to tracing how a callee's lock write gets its `how` (check_walks → order.nika → touch.nika `door_at`). It took about 10 turns.
2. **Looked up:** I had to find ADR-races-v1 D3 and D4, ADR-281 D26 and ADR-async-v7 D13 myself, plus `std.contracts` `SharedMut::set(after)`. I also had to work out that detached tasks are never checked against each other. The brief could have named D3 and D13.
3. **Checks:** the probe on HEAD, the detached and plain-set variants (these settled the premise), the direct `set(after)` probes (wasted: one was a parse error, one gave the NK2127 noise), the any_order probes (found the defect), the known test on `$NIKAIA_OLD`, one cycle, the filtered tests, clippy and pre-push. One `sleep 1` call was wasted.
4. **Change that would save most:** before acting on a claim that "the same program with X passes", run X with the operation removed to see whether X is checked at all. A builder.md line saying this would have saved the most.
5. **What the issue lacked:**
   - wrong I5: the issue rests on "the same program with `async(detached)` passes", but that is no evidence, because NK2104 skips detached tasks (a plain `set` passes there too).
   - broke I6: the expected result contradicts ADR-races-v1 D3 ("any `set` meets as before"), and neither the issue nor the comment names D3 or says it changes.
   - knowledge: Core | ADR-races-v1 D3/D4 decide which writes to one lock from two tasks are order-free.
6. Traps for the next builder:
   - Fact: Probes | `async(detached)` tasks are free tasks (ADR-async-v7 D13) that NK2104 never checks against each other, so a detached twin passing proves nothing about the check.
   - Fact: Probes | A task lambda whose door is wrapped in `catch { … }` (`list.set(v; after: s) catch { return 0 }`) is not read as a door and draws NK2127 instead of NK2104, so probe doors through a named function.
7. Facts for the next builder in this area:
   - Fact: NK2104 races | A task's lock writes get their order-free `how` in three places: `check_walks_door_on` for direct doors, `door_at`/`lock_doors` in touch.nika for a callee's doors, and `check_walks_mark_any_order` for any_order across both (added 2026-12-20, 2bab6a91).
   - Fact: NK2104 races | The verdict is `verdict_beside`/`open_order` in order.nika, using `Reached::in_any_order` in touch.nika (same non-empty `how` on both writes).
