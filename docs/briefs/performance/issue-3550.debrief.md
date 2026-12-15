1. **Most turns and time:** building a Nikaia program against a winnow-grammar branch. A project `.cargo/config.toml` `[patch]` was ignored, because Cargo runs from the user cache dir. A `NIKAIA_SYSROOT` copy failed with NK1343 (two engine copies). What worked was a separate `CARGO_HOME` with `[patch]`, and finding that took many turns. Low disk (2.3 GB free) also cost turns.
2. **Looked up:** where the second check comes from. The macro's `Parser::take` in `capture_bytes`/`capture_text` causes it, not `scan_to_bytes`. I also looked up winnow 1.0.5's `Take` (`next_slice` does a checked `split_at`) and how 1brc is built for callgrind (codegen-units=1, `user-pool = 1`, the 1M input file).
3. **Checks run:**
   - callgrind and objdump before and after on 1brc;
   - the new unit test, failing and then passing;
   - winnow-grammar's `cargo test --workspace` and clippy;
   - the output compared with `naive`.

   Wasted: one comparison against the wrong `out.naive` (it belonged to another input), and the two failed patch attempts.
4. **Change that saves the most:** in builder.md or Core, how to count a Nikaia program built against an unmerged winnow-grammar branch: the `CARGO_HOME` with `[patch]`, plus a worktree of `/home/user/winnow-grammar`.
5. **What the issue lacked:**
   - `wrong I7`: it blamed `scan_to_bytes`, which already uses `take_in_bounds`. The check is the macro's `::winnow::Parser::take(#inner)` in `codegen/expr.rs` `capture_bytes`.
   - `broke I9`: the "pin on merged main" step needs the owner's merge, and no builder can do it.
   - `knowledge: Core | a project's .cargo/config.toml does not reach a Nikaia program build, because Cargo runs from the user cache dir.`

**(6) Traps:**

Fact: Core | Nikaia program builds run Cargo from the user cache dir and bake the winnow-grammar git rev into the manifest. To test a winnow-grammar branch, set `CARGO_HOME=<dir>`, symlink `registry` and `git` to `/root/.cargo`, and add a config.toml with `[patch."https://github.com/keywan-ghadami/winnow-grammar"] winnow-grammar = { path = "<worktree>" }`.

Fact: Core | `/home/user/winnow-grammar` may sit on another agent's branch, so work in a `git worktree add` from `origin/main`, not in the clone.

**(7) Work-area facts:**

Fact: Measuring | 1brc hot path: `winnow_grammar::rt::accepted::<..>`. Measure with callgrind `--branch-sim=yes` on `target/brc-bench/measurements-1000000.txt`, `user-pool = 1`, codegen-units=1, and `RUSTFLAGS='-C debuginfo=1 -C strip=none'`.

Fact: Measuring | 1brc on 1M rows, 2026-12-13, develop 78be8c5ab with winnow-grammar 9562bd0: 149,475,672 Ir, Bc 21,589,461. Against branch `claude/bytes-until-scan` 0e01542: 146,667,506 Ir, Bc 19,601,506.

Fact: Measuring | After 0e01542 one checked split is left in the 1brc hot function: the `Take` around `ascii_run` in `rt::bytes::dec` (#3548).
