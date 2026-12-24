1. **Most cost:** tracing where the stream window comes from. I read `grammar.rs`, then the winnow-grammar checkout (`ParseContext`, `items_once`, `scan_window`, `reclaim`), and then had to check whether nikaia-std could keep the count itself (its own `Held` in `io.rs` sits below the engine, so it can't). That was about 10 turns, all needed to show the run was blocked.
2. **Looked up:** where `origin` is set (winnow-grammar `src/rt/stream.rs` `items_once`); that the pin da60154 is behind `main` 0b71269 and its runtime split into `winnow-grammar-rt`; the CLAUDE.md rule that winnow-grammar work goes only through a pull request the owner merges.
3. **Checks:** the issue's probe on `$NIKAIA_OLD`, which reproduced it. `git ls-remote` plus a clone of winnow-grammar to see its newer commits (I deleted the clone afterwards). Nothing was wasted, and no build was started.
4. **Change that would save the most:** the driver should tag an issue whose fix lives in winnow-grammar (anything under `ParseContext` or the stream driver) as needing an engine pull request, and not queue it for a builder without GitHub.
5. **What the issue lacked:**
   - `broke I9`: the fix needs a winnow-grammar pull request plus a pin bump, and a builder without GitHub can do neither; the issue doesn't say so.
   - `rules-gap`: the supervisor's decision comment doesn't say where the counter lives (engine or std). No rule asks a decision to name the crate it changes.
   - `knowledge: Core | the @stream window and its dropped bytes belong to winnow-grammar's rt/stream.rs; nikaia-std sees only ParseContext::origin`.
6. Fact: Core | A grammar `@stream` defect that needs more than `ParseContext::origin` (the bytes dropped before the window) can only be fixed in winnow-grammar(-rt) through an owner-merged pull request, so check the engine's `items_once`/`scan_window` before planning a nikaia-std fix.
   Fact: Core | Nikaia's winnow-grammar pin da60154 is behind `main` 0b71269 (2026-12-20), which split the runtime into the `winnow-grammar-rt` crate, so any engine fix also needs a pin bump over that split.
7. Fact: none
