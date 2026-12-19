Result: done
Files: crates/nikaia-std/src/compiler/emit_needs.nika crates/nikaia-std/src/compiler/emit_program.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_needs.rs crates/nikaia-std/src/compiler/lowered/emit_program.rs tests/compiler/tests/an_own_fn_named_like_a_prelude_function_is_not_warned.nika tests/compiler/tests/an_own_fn_named_like_a_prelude_function_is_not_warned.stdout tests/compiler/tests/an_own_fn_named_like_a_prelude_function_is_not_warned.stderr
Commit: A program's own fn named like a prelude function no longer leaks rustc's hidden_glob_reexports warning
Body: Probe `fn panic(msg: String) {}` + `fn main() throws { println("hi") }` with `nikaia run` (not `check`, which was always clean) printed `warning: Private item shadows public glob re-export.` at the fn line on HEAD ec494e376; a local item shadowing the prelude glob is meant to work (comment in `Needs::preamble`, emit_needs.nika). Cause traced: the crate's `pub use nikaia_std::prelude::*` re-export plus rustc's `hidden_glob_reexports` lint, which fires on the shadowing item, so an `allow` on the `use` line does not reach it (tried in plain rustc). Fix: new `EMIT_PROGRAM_GLOB_SHADOWING` (`#![allow(hidden_glob_reexports)]`) written at every crate root beside the recursion limit, in `emit_program_preamble` (one file) and `Needs::preamble(root)` (a package); a two-file package probe went from 1 warning to none. The unused-variable and never-used warnings of the same probe are Nikaia's own translations, by design.
Fixes: #2611
Tests: new tests/compiler/tests/an_own_fn_named_like_a_prelude_function_is_not_warned failed on $NIKAIA_OLD (the warning on stderr), passes --both-settings on the new binary; lower-std fixpoint stable; cargo clippy -p nikaia-std --features compiler -D warnings clean; cargo fmt --check clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A top-level function of a program's own named like a prelude function (`fn panic`) no longer draws rustc's "private item shadows public glob re-export" warning.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests absent; disk 14G free of 252G, no new entry over 100 MB)
Reviewed: aad35b5afb60b1747bf9264da1af7e08d01eb103525369f448c7b937195c9717
Pushed: local 9333b48dbd42619d422630211e36db6ef98a0643
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
