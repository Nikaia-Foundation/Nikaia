Result: done
Files: crates/nikaia-std/src/compiler/view_changes.nika crates/nikaia-std/src/compiler/lowered/view_changes.rs crates/nikaia-std/src/compiler/lowered.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/lend_field_view_to_mut_self_method.nika tests/compiler/tests/lend_field_view_to_mut_self_method.stderr tests/compiler/tests/a_copy_or_a_scalar_handed_to_a_mut_self_method_is_accepted.nika tests/compiler/tests/a_copy_or_a_scalar_handed_to_a_mut_self_method_is_accepted.stdout
Commit: NK2305 refuses a view of a value handed to a method that changes it
Body: view_changes.nika extends ADR-views-v4 D11 to a method's receiver: a call of a method that changes its receiver refuses an argument it borrows that reads the receiver's place, written (`self.use_it(self.f)`, `self.use_it(self.fs[0])`) or through a view (`let f = self.fs[0]`, `let f = self.funs.get(k) ?? return 0`, and a `match self.funs.get(k)` arm's name, which is now a view of `self`); a scalar, a copy or a value the call makes is read first and stays accepted. `get` views are call-only (`lent_only`), so their later uses are not followed. The spec's NK2305 row says so.
Fixes: #1300
Tests: new lend_field_view_to_mut_self_method (NK2305; on the unfixed binary it FAILED with NK1343 rustc error) and a_copy_or_a_scalar_handed_to_a_mut_self_method_is_accepted (prints 50), both --both-settings; 340 tests/compiler tests (NK2305 .stderr + view/lend/_get/in_place/mut_self filters) pass; lower-std fixpoint clean; clippy nikaia-std clean; pre-push green
Gate: green
Deviation: none
Changelog: NK2305 for a view handed to a method that changes its source - `self.use_it(self.f)`, or a `match self.funs.get(k)` arm's name handed to a `ref mut self` method, was a rustc borrow error (NK1343) and is now refused with NK2305, its help naming `.clone()` (ADR-views-v4 D11).
Issue: ok
Friction: none
Disk freed: none; target/nikaia-project-tests absent, / 23G free of 252G, no new cache entry over 100 MB
Reviewed: 9def4f588ca29eb9098dd657df8ff3559e773d96511da37ee2eb70f228f7cea8
Pushed: local 8af7af1741784ddfd77c5e0b23e69174e05f77bb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
