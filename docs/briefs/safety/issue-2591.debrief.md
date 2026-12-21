1. **Most turns:** working out how far the fix should reach. My first draft warned on every tainted name passed at a `root` parameter, which gave 2 false NK1308 warnings in `drive.nika:1715`. Then I found the `.clone()` gap in `raw_sink_root`, which made guarded bound roots warn falsely. Each cost a lower-std/build cycle. Blessing the test also took two rounds: the first bless wrote no `.stderr` until one existed.
2. **Looked up:** how `ParamSink` and `known_sinks` carry a sink through pass 1, and that `raw_sink_dir` is null for a parameter. I also had to learn that `path::is_below` proves only immutable names (ADR-raw-sinks-1 D14), which is what broke `adr-rename` and `check-adr-refs`.
3. **Checks run:**
   - The issue's probe on both binaries, and the new test on `$NIKAIA_OLD`, where it failed before the fix.
   - Ten `--both-settings` filters, all passing.
   - An NK1308 sweep of `scripts/*.nika`, old binary against new, plus clippy, fmt and pre-push.
   - **Wasted:** the guarded-mutable probe, which warns by design, and the overlapping `sink`/`raw_sink`/`root` filters.
4. **One change that saves the most:** builder.md should say "when a prover change can add warnings, diff the NK1308 counts of `scripts/*.nika` old against new before the first commit". That sweep is what found the over-reach and the two scripts.
5. **What the issue lacked:**
   - `wrong I7`: it suspected `raw_sink_parts` near line 2803. The actual cause was the `fs::` branch skipping a root it could not see as `Dir`, plus `raw_sink_root` returning on a method call before looking up the name.
   - `rules-gap`: it did not say that a fix here can make our own scripts warn when they guard a `let mut` binding.
6. Fact: Ledger and bounds proofs | `path::is_below(x)` proves nothing when `x` is a `let mut` or a loop variable, so rebind it with `let x = x` before the guard (ADR-raw-sinks-1 D14).
   Fact: Core | `nikaia test --bless` writes no `.stderr` for a new test unless an empty one exists first.
   Fact: Core | In a test, `fs::Root::Dir(".").join("k")` stops with "name leaves the root". Use `fs::scratch()` and create `k` under it.
7. Fact: Raw sinks | Key file `crates/nikaia-std/src/compiler/prover_walk.nika`: the `fs::` branch of `prover_raw_sink`, plus `raw_sink_through`, `raw_sink_root` and `raw_sink_root_through`. Measure by sweeping NK1308 counts over `scripts/*.nika`. On 2026-11-21 at 82b3ede7 the counts were agent 3, drive 328, issue-check 1, unchanged from the old binary.
