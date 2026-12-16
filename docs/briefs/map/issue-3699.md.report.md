Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/conversion_of_a_ref_self.nika tests/compiler/tests/conversion_of_a_ref_self.stdout
Commit: Copy a lent number out at bits_as_, truncating_ and checked_
Body: The checker marks a named receiver that is a view of a value that copies (a `ref self` of `i64`) as copied out (`copied_views`, ADR-387 D1) when the method is `bits_as_*`, `truncating_*` or `checked_*`, so the emitter writes `*self as u64` and `u64::try_from(*self)`; before, rustc refused `&i64 as u64` and `TryFrom<&i64>`. Loop items and closure parameters were already copies and still are.
Fixes: #3699
Pushed: local e6146f690fea0729c7d458f41b3fdb6cfd5a3647
Tests: new conversion_of_a_ref_self (bits_as_u64, truncating_u32, checked_u8 on a ref self, plus loop and closure forms) passes --both-settings; it failed on $NIKAIA_OLD (NK1343 `casting &i64 as u64`, `as u32`); pre-push green incl. expectations (834 tests); lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: `bits_as_*`, `truncating_*` and `checked_*` on a `ref self` of a number compile (they read the number, not the reference).
Issue: complete
Friction: none
Disk freed: none (cache 1.6G, 36G free)
Reviewed: deec79787726c456104b9df945a935d2ec93184ca7650555602ff341cad8f21a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
