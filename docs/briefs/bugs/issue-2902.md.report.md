Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/modules.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_lent_option_element_coalesced_with_a_made_value.nika tests/compiler/tests/a_lent_option_element_coalesced_with_a_made_value.stdout
Commit: A for over a lent list of options binds a view of each option
Body: check_core_stmt_for (traced) made a lent element a view only for a Ty::Named, so a `Bytes?` element stayed an owned `Option<Bytes>`; `b ?? Bytes([])` then fell to `index::or(&Option<Bytes>, || Bytes.into())` and rustc refused it (NK1343). Over `v.iter()` with a tuple head, check_core_stmt_lent_walk_parts gave no lent parts at all. Now a lent option of a value that does not copy (Nullable of a Named, not a copy), from the list, a call, a `??`, or a lent walk's tuple part, is bound `ref T?` and marked lent as a match binds one: the made fallback goes into a slot as at a `ref Bytes?` parameter, `b` handed to `ref Bytes?` is opened `b.as_deref()`, `b ?? X` pushed to a `Vec[Bytes]` is NK1102, and `b` read again after `??` or `let x = b` no longer draws a bogus NK2105. Lowered `modules.rs` now writes `Text::from(it.to_string())` for `package?.clone()` over a `[String?]`, which is the same copy.
Fixes: #2902
Pushed: local 649a8f27f6c2c44ceb0376d00a614f3dec627dcc
Tests: new tests/compiler/tests/a_lent_option_element_coalesced_with_a_made_value ok with --both-settings; on $NIKAIA_OLD (4ea77b78f) it fails with NK2105 "You're using `b` again, but it was given to `??`" at lines 13 and 22 (each line alone gives the issue's NK1343); filters coalesce, lent_tuple, lent_option, text_option, a_for_over, tuple_a_lending, option_parameter, list_of_options: 68 passed; lower-std reaches its fixpoint; cargo fmt clean; clippy --all-targets green
Gate: green
Deviation: none
Found: a view option handed to a keeper of `T?` is let through and rustc refuses it: `fn f(v: ref Vec[Bytes?], mut all: Vec[Bytes?]) throws { for b in v { all.push(b) } }` and the match form `match e { E::Two { a, b } => all.push(b), else => {} }` over `e: ref E` with `enum E { Two { a: i64, b: Bytes? }, No }` each give NK1343 "mismatched types ... found reference `&std::option::Option<_>`" on a HEAD build (also on 4ea77b78f); they should be NK1102 with `.clone()` as the help (Part I 6.5), as `all.push(b ?? Bytes([]))` into a `Vec[Bytes]` now is; suspected: the keep check in check_references/check_arguments takes `Nullable(view Bytes)` as fitting `Nullable(Bytes)` (Ty::fits); settled by running `fits` on the two types
Needs: none
Changelog: A `for` over a lent list of options (`Vec[Bytes?]`, `Vec[(String, Bytes?)]`) binds a view of each option, so `b ?? Bytes([])` runs where it failed with NK1343, and the element handed to a keeper is NK1102.
Issue: broke I5: the probe calls `size`, which std does not have (NK1117); the runs defined `fn size(b: ref Bytes) -> i64 { b.len() }`
Owner: none
Comment: none
Friction: none
Disk freed: none (nikaia-project-tests 1.4G, / 9.9G free, no new entry over 100 MB)
Reviewed: 21d86bd28251f21638d1135a87d6b7d55c5924da00c9e5914255b1ad11c7727b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
