1. **Most cost:** running `nikaia fmt` on the compiler `.nika` files. It rewrote hundreds of lines I hadn't touched (526 in emit_core_flow alone), so I put back HEAD's copy and reapplied my hunk by hand three times. The second biggest cost was the three red tests after the fix: they came from a separate emitter defect (no `__owned()` on a typed channel), and finding it took a full lower-std/build cycle.
2. **Lookups the brief could have given:** that the Rust adapter `crates/nikaia/src/contracts/throws.rs` `contribution()` fills `result` only from a callee's signature. Also that checker facts reach Rust as `checked[at].facts`, and that `CheckWall` is thrown through `grammar_run_driver`, so naming the type changes its signature.
3. **Checks:**
   - Ran: the issue probe; the old-binary fails-before runs; `--filter throw` (58), `--filter grammar` (134), both new tests with `--both-settings`; clippy, `cargo fmt`, pre-push and `--only expectations`.
   - Wasted: `--filter grammar_run` and `cargo test --lib contracts::throws::` matched 0 tests. The `scripts/probe.nika --file` call failed on a scratchpad path.
4. **One change:** builder.md should say that `nikaia fmt` on an existing compiler `.nika` may reformat the whole file, so run it on a scratch copy and keep only your hunks. It now says to fmt every changed `.nika`.
5. **What the issue lacked:**
   - `knowledge: Lowering | the throws inference is split between throws.nika and the Rust adapter contracts/throws.rs, whose contribution() names a result only for calls.`
   - `rules-gap`: nothing told me that typing more throws makes typed channels carry structs of views, which needs `__owned()` in emit_core_flow.
6. **Traps:**
   - Fact: Core | `nikaia fmt` on crates/nikaia-compiler/src/*.nika can rewrite hundreds of lines you didn't touch; keep only your hunks before committing.
   - Fact: Core | `scripts/probe.nika --file` only accepts a path relative to the working directory, so run a scratchpad probe with `cd $S && target/fast/nikaia run p.nika`.
   - Fact: Lowering | a change that types a `throw` more precisely can change a lowered driver's error type (grammar_run.rs became `Thrown<CheckWall>`); the Rust caller then unwraps it with `.split().0`.
7. **Work area:**
   - Fact: Error sets | the type a `throw` raises comes from check_core_expr.nika (`thrown_types` in CheckFacts), throws.nika `a_contribution` and contracts/throws.rs `contribution` (2026-12-15, 9ae0dde6).
