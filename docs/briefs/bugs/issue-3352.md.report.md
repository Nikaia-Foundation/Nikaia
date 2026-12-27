Result: done
Files: crates/nikaia-std/src/compiler/check_decls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_decls.rs tests/compiler/tests/a_method_on_vec_is_refused_by_the_checker.nika tests/compiler/tests/a_method_on_vec_is_refused_by_the_checker.stderr
Commit: A method called on `Vec` named as a value is refused by the checker (NK1171), not by rustc
Body: Probe `fn main() throws { let b: Vec[u8] = Vec.filled(0 as u8, 4); println(f"{b.len()}") }` on 4d58a1c24 gave NK1343 (rustc: no method `filled` on `List::<_>::new`); any `Vec.x(..)` did. Expected NK1171 as for `String.with_capacity` (Part III C.1, #2113, test code_has_no_methods). Cause traced: `CheckState::function_as_a_value` (check_decls.nika) keyed a std type's name to its `T::new` only for contract types and Part I scalars; `Vec` is neither, so the bare name read as Unknown and `check_core_call_on_code` let the call pass. Now any bare name whose `name::new` the ledger has stands for that constructor. Side effect: `let f = Vec; let b: Vec[u8] = f()` now checks and runs (printed 0; was NK1245).
Fixes: #3352
Tests: new tests/compiler/tests/a_method_on_vec_is_refused_by_the_checker (both settings green; on $NIKAIA_OLD it fails with NK1343); code_has_no_methods green; lower-std fixpoint stable; clippy, cargo fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A method called on `Vec` named as a value (`Vec.filled(..)`) is now refused by the checker with NK1171, as on `String`, instead of reaching rustc as NK1343.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.4G, / 6.6G free, no new cache entry over 100 MB)
Reviewed: 709c7aed1d7a08249495eb4146231aa2b33bb7471f62a949f09f001a63f6750e
Pushed: local 1ca52b36ff539038fc52d585fcc4db0e5633aaf7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
