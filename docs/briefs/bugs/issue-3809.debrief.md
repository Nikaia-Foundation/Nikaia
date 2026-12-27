1. **Most time:** two build cycles, the first over 10 minutes. The compiler fix and its first use (`threads.nika` without `.drain()`) had to be built in that order. One foreground wait hit the 600 s limit. My first test shape cost a few turns: a `return one` callee is `from` its parameter (ADR-views-v5 D8), so NK1105 there is by design.
2. **Looked up:** the current path of `threads.nika`, how `lower-std` checks `test` blocks (`sysroot.rs`, `check_program_body`), D34 and D8, and the #2229 fix with its test, which was the model for mine.
3. **Checks:** `lower_mine` (3 min, reproduced it), the known defect on the old binary, two cycles, `test --std` (279 passed), clippy, pre-push (1030 expectations). Wasted: one clippy run whose output I cut with `head`, two `--std --filter` runs that matched 0 tests, and `nikaia check` on a test block, which reported nothing even for a wrong argument type.
4. **One change:** have the brief list earlier fixes on the same path; "`lower-std` checks test blocks in place, see the #2229 fix" leads straight to the cause.
5. **Issue lacked:**
   - `wrong I7`: the suspected `check_function_kept_params` was not the cause; `check_program_body` never set `flow.last_walks`.
   - `wrong I5`: the path is now `crates/nikaia-compiler/src/threads.nika:438`.
   - `knowledge: Lowering and lower-std | lower-std checks a file's test blocks in place through check_program_body, while a project's become functions before the check.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A per-body table that check_function_fn sets in state.flow must also be set in check_program_body (check_program.nika), or lower-std checks test blocks without it (#2229, #3809).`
   - `Fact: Core | nikaia test --std --filter matches the underscored test name (the_worst_of), not the title as written.`
   - `Fact: Probes | nikaia check F.nika printed no error for a wrong argument type inside a test block (2026-12-24, HEAD fe261520d3), so a clean check proves nothing about a test body.`
7. `Fact: none`
