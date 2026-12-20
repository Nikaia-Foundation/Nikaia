1. **What cost the most:** the checker defect. A guarded join that a function hands back drew NK1308 when its prefix was a local binding. Narrowing it down and writing `reads_clean` took most of the run. Next was a cold `lower-std` and build cycle of about 20 minutes. Last, I ran `nikaia fmt` on `scripts/agent.nika`, which rewrote the whole file, and I had to redo my edits on HEAD's version.
2. **What I looked up:** ADR-397 D1 (`env::var` is the operator's), `path::is_below` / `is_component` in `runtime/paths.nika`, and the `nikaia test --filter` form. I also had to find out which tests run `agent.nika` with briefs under `/tmp`, and that `drive.nika` passes a relative `--dir`.
3. **Checks:** `check scripts/agent.nika`; the new test on the old and new binary; `--both-settings` runs filtered on a_function_handing, a_guarded_join, outside, raw_sink and agent_; `test --std --filter prove`; `pre-push`; the commit dry runs. Wasted: `nikaia fmt --check` and `nikaia fmt` on scripts, since `pre-push` only runs `cargo fmt`. Also the first `test … a_clean_local` call, which used a positional argument instead of `--filter`.
4. **One change:** have builder.md say "`nikaia fmt` only the files you created; `scripts/*.nika` are not fmt-clean, and `pre-push` checks only `cargo fmt`". The brief could also list the tests that run the script and depend on the brief's location.
5. **What the issue lacked:**
   - `wrong I7`: it claimed no D11-D14 form covers a transcript under `~/.claude`. ADR-397 D1 plus a D14 guard covers it, once the checker defect is fixed.
   - `broke I5`: no probe of a function that hands back a guarded join after a local prefix, the shape that failed.
   - `rules-gap`: it did not name the tests (`agent_script`, `agent_effort`) that break under `Dir(".")` because their briefs lie in `/tmp`.
6. **Facts for the next builder:**
   - Fact: Core | `nikaia fmt` rewrites whole `scripts/*.nika` files (tabs, line splits), and `pre-push` checks only `cargo fmt`, so never `nikaia fmt` an existing script.
   - Fact: Core | Run one test program with `nikaia test --project tests/compiler --filter NAME`, not a positional NAME; add `--bless-stderr` to create its `.stderr`.
   - Fact: Lowering | A script moved to `fs::Root::Dir(".")` throws `Outside` for its tests' `fs::scratch()` briefs; run such tests with `dir: tmp` and symlink `target/` and `scripts/` into it.
