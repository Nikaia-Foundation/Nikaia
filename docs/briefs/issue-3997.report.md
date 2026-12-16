Result: done
Gate: green
Tests: new tests/compiler/tests/a_named_chain_pausing_over_a_list_folds_finds_and_compares.nika (.stdout `16 true true 6 8 2 7`: a `map` with a pausing lambda over a `Vec[i64]` kept in a name, walked by `fold` (the issue's probe), `any`, `all`, `find`, `max`, `min`, and a pausing `filter` kept and folded), --both-settings ok; on the pre-fix binary (aee20f973) the issue's probe drew NK1343 (`fold` exists for `__NikaiaChain<...>` but its trait bounds were not satisfied), run as a scratch probe before the change, no unstashed run (shared checkout); --both-settings --filter pause 15 ok, fold 14 ok, chain 38 ok, seq 12 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (second lower-std left lowered/ as the build read it); cargo fmt, clippy -D warnings clean, pre-push green
Deviation: none
Found: none
Needs: none
Changelog: `fold`, `any`, `all`, `find`, `max` and `min` on a chain kept in a name whose step pauses over a list are the loop the compiler writes; they were accepted by the checker and refused by rustc (NK1343)
Issue: fits I1-I13; I7 traced cause confirmed: emit_kept_walk declined every walk that cannot fail, and the paused state's own consumers have none of the six
Friction: none
Body: emit_kept_walk (emit_core_calls.nika) takes a kept pausing walk that cannot fail for `fold`, `any`, `all`, `find`, `max` and `min` (not a lending one); emit_owned_walk gets `failing`, and without it binds each item of the chain's `next` as it is, not as a `Result`; the block ends `Ok::<_, ::core::convert::Infallible>(result)` and is unwrapped with `.unwrap_or_else(|never| match never {})`, with no `?`. `count`, `join`, `sum`, `collect` and `nth` stay the paused state's own consumers. nikaia.proofs is lower-std's output. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_named_chain_pausing_over_a_list_folds_finds_and_compares.nika tests/compiler/tests/a_named_chain_pausing_over_a_list_folds_finds_and_compares.stdout
Commit: A named chain whose step pauses over a list folds, finds and compares
Fixes: #3997
Reviewed: f8c3d99baa62d1d740560aa677b25e8179242914b124dd1ce7edfa972eabfd3c
Pushed: local 45cc324e7dbf29aa43c7e6c6919c445c2eb23822
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
