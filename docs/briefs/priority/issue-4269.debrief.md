1. **Most time:** waiting. The first `lower-std --findings` census ran about 10 minutes, and the lower-std → build → lower-std cycle about 15. Before that I spent about 30 turns finding where warnings become pass/fail: `project_check_check`, the cache replay in `project_lower.nika`, lower-std's own checks in `sysroot.rs`, and the test runner's host in `project.rs`.
2. **Looked up, could have been handed:** that `nikaia` holds no `unsafe`, so `set_var` is out (hence the re-run). That lower-std drops warnings silently unless `--findings` is given. That NK1261 carries no `CheckEdit`, so `fix` could not clear it. Where `nikaia test` builds and runs programs (`ProjectTestsProgramHost::compiler/built/ran_batched/explained`).
3. **Checks run:** new tests plus old-binary runs, the fix/batch/bless/nikaia_test filters (41), clippy, lib unit tests, the lower-std fixpoint, pre-push, and the deny census. Wasted: three `sleep` waits polling the cycle. Two lower-std passes refused on my own Nikaia slips (NK1125, NK2106) that a `probe.nika --check` of the snippet would have shown first.
4. **One change:** a move-block issue should carry its size census (warnings by code, from `lower-std --findings`) and the order of its items. I would have planned item 1 plus a fix tool from the start instead of scoping mid-run.
5. **What the issue lacked:**
   - broke I4: item 2 has no size figure (5,082 warnings in the tools package alone), and NK1308 is a policy choice per site, not a `fix`.
   - rules-gap: the issue doesn't say that item 3 cannot land before item 2.
   - knowledge: Core | lower-std discards tools-file warnings unless `--findings` is given, so nobody sees them.
   - knowledge: Scripts | the `nikaia` crate has no `unsafe`, so passing a CLI flag on to nested runs through the environment means re-running the compiler.
6. **Traps for the next builder:**
   - Fact: Core | `cached?.field.method()` is NK1125 and `x.field ?? value` on a borrowed `x` is NK2106; write `(cached?.field ?? "")` and `x.field?.clone() ?? …`.
   - Fact: Tests and the gate | `nikaia test` runs test programs and report checks with `NIKAIA_DENY_WARNINGS` removed, and builds `.stderr`/`.stops` programs alone without it (#4269).
7. **For the next builder in this area (new topic: Warnings and deny):**
   - Fact: Warnings and deny | the switch lives in `project_check_denied`/`project_check_denying` (`project_check.nika`); the hit-is-miss rule is in `project_lower.nika`; lower-std's cache key uses `denied_key` (`sysroot.rs`); the CLI re-run is in `main.rs` `run()`.
   - Fact: Warnings and deny | measure with `target/fast/nikaia lower-std --findings [--deny-warnings]`, about 10 minutes, writes nothing.
   - Fact: Warnings and deny | 2026-12-20 at a5c3fad17: 5,082 tools-package warnings (4,033 NK1261, 583 NK1350, 429 NK1308, 18 NK1216, 15 NK1111, 4 NK1385, 3 NK1217); at 54b57eb4 the switch refuses 260 of 286 files.
   - Fact: Warnings and deny | `nikaia fix --only NK1261 PATH` (54b57eb4) and `--only NK1350` clear the mechanical part; NK1308 needs `[allow]` decisions.
