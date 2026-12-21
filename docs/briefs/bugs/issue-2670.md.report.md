Result: done
Files: crates/nikaia-compiler/src/emit_core_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_types.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/kept_fn_taking_lent_code.nika tests/compiler/tests/kept_fn_taking_lent_code.stdout
Commit: A kept fn type that takes code with a text parameter lowers without a second for<'call>
Body: Probe (ref dropped, NK1261/NK1383 since): `fn high(h: fn(String) -> i64) -> i64 { return h("ab") }` / `fn len(s: String) -> i64 { return s.bytes.len() }` / `let hi: fn(fn(String) -> i64) -> i64 = high; println(hi(len))` gave NK1343 ('call shadows, lifetime may not live long enough, borrowed data escapes); now prints 2 (Part I 5.3). Cause traced: emit_core_types.nika, the kept-code branch of the type writer counted a parameter as lent when its text held `&`, and the inner `Kept<dyn for<'call> Fn(&'call str) ...>` (owned, 'static) does; the outer async type got its own `for<'call>`. New `lends_outside_kept` skips the text inside a nested `nikaia_std::func::Kept<...>` at the three lent checks.
Fixes: #2670
Tests: new kept_fn_taking_lent_code (both settings) green, failed on $NIKAIA_OLD with the three NK1343 notes; filters kept, code_ green; a_proof_only_the_new_engine_finds_is_kept_as_its_log red on $NIKAIA_OLD too (develop's); lower-std fixpoint stable; clippy -p nikaia-compiler clean; pre-push green (expectations 984)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A kept function type whose parameter is code taking text (`fn(fn(String) -> i64) -> i64`) now builds instead of failing in rustc with a shadowed `'call` lifetime.
Issue: complete
Friction: none
Reviewed: 6b6f68c88a64bb2e7760794f7efd55435a90b85d84217f1b5779806aa6f27e04
Pushed: local e4531ee5ac69d261bc7315a6b70ca436dadc7d16
Disk freed: none (cache 1.8G, 21G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
