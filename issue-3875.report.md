Result: done
Gate: green
Files: crates/nikaia-compiler/src/wait_order.nika crates/nikaia-compiler/src/lowered/wait_order.rs crates/nikaia-compiler/src/lowered.rs
Commit: Keep the name wait_order_bind pushes whole, so the compiler's own code draws no NK1394
Changelog: none (the compiler's own code: `wait_order_bind` pushes its `name` itself instead of a copy, and the loop over a `let`'s names hands each over itself).
Fixes: #3875
Tests: a_name_handed_to_a_keeper_before_a_return_is_moved (new, --both-settings ok; on the binary built from HEAD e87709a97 it drew NK1343, rustc E0597 "`name` does not live long enough", and the Dec-12 release binary lowers both of its shapes to `either(&name)`); nikaia test --filter either 27/27, mixed 33/33, return 78/78; cargo test -p nikaia-compiler --lib text_tiers:: (0 tests); clippy --all-targets -D warnings clean; pre-push green; `nikaia check crates/nikaia-compiler/src/wait_order.nika` (the whole compiler package) 0 errors, 0 NK1394
Deviation: of the eight callers the issue lists, only the loop over a `let`'s names (`for word in words`, line 394) drops its `.clone()`; the others hand `world.words.resolve(x)` or `words[k]`, views of a list or of the interner that the kept `name` cannot hold, so their copy stays where it is needed
Deviation: commit 1 carries its own LOWERED_DIGEST and nikaia.proofs (lower-std run on the tree without the wait_order edit), commit 2 the final digest
Found: none
Issue: wrong I7: the suspected cause (text_tiers picking a borrowed tier for `names` because `name` reaches it without `keep`) was half right; the tier pass (`late_*` walk in text_tiers.nika) did not see a call right before `return` as the name's last use on its path, so `wait_order_let` lent `&name` at the five calls followed by `return` (lines 352, 359, 366, 373, 383) and moved it at the last; the lent ones made the parameter mixed and `names` `Vec<EitherText<'a>>`. The NK2302 with `keep` is the views-3 transition rule (one `keep` opts the whole file in), not a defect
Friction: one cycle was lost because the first `lower-std` of the cycle (old binary) re-lowered wait_order.nika with the site edit still in place, which could only break the build; a cycle for a tier fix plus its first user must revert the user first. A first version of the fix (an `if` without `else` opened as a branch) changed sharing.rs and emit_stmt.rs; the version committed changes no lowered file but text_tiers.rs and wait_order.rs
Reviewed: 3427f825f9494009094941e60872c1389f355830727f3ede04b2246300a00a90
Pushed: local 0fcc4361c69813ddbc110fd9e22346ae7c870755
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
