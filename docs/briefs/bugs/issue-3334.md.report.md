Result: done
Files: crates/nikaia-std/src/compiler/check_arguments.nika crates/nikaia-std/src/compiler/check_references.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arguments.rs crates/nikaia-std/src/compiler/lowered/check_references.rs tests/compiler/tests/a_shared_number_handed_to_a_lent_number_is_copied_out.nika tests/compiler/tests/a_shared_number_handed_to_a_lent_number_is_copied_out.stdout tests/compiler/tests/a_shared_open_number_handed_to_a_lent_string_is_refused.nika tests/compiler/tests/a_shared_open_number_handed_to_a_lent_string_is_refused.stderr
Commit: check: a Shared of a word that copies, handed to a parameter of the word, is copied out of it
Body: Traced: `Shared::deref` gives `ref T`, and `named_fits` lets no view fit a plain `i64`/`bool`, so `check_arguments` refused with NK1102. Now, for a plain-variable argument (the ADR-233 D4 rule), a hull whose deref is a view of a copying word that fits the parameter is recorded in `copied_args`, and the emitter writes `*c`. An open-number hull (`Shared(7)`) is copied out only to an integer parameter. Same-area fix: an open hull's deref is unknown and fit any lent parameter (`String`, `Vec[i64]`, `Bytes`), which ended in rustc NK1343. `the_compiler_writes_the_reference` no longer lends through it, so the checker refuses it with NK1102.
Fixes: #3334
Tests: new test a_shared_number_handed_to_a_lent_number_is_copied_out (--both-settings ok; the old binary failed it with NK1102 on peek/flip/Meter::above); new test a_shared_open_number_handed_to_a_lent_string_is_refused ok (the old binary gave NK1343); --both-settings filters a_shared 22, shared 34, hull 4, lent 168, open 30, view_of 51, copies 15, all ok; lower-std fixpoint ok; pre-push green; clippy not run (only lowered .rs changed)
Gate: green
Deviation: none
Found: a `Shared` field handed to a parameter of its number is refused: `struct Box { c: Shared[i64], }` `fn peek(c: i64) -> bool { c > 2 }` `fn main() throws { let s = Box { c: Shared(3 as i64) }; println(peek(s.c)) }` gives today (HEAD build) `NK1102: peek expects c to be i64, but you're passing Shared[i64]`; it should print `true` (Part I 6.2, a lent parameter handed a shared value is a view of the value inside it). Suspected cause: the copy-out in check_arguments.nika (#3334) is gated on `check_arguments_a_variable`, as ADR-233 D4 is for a name; settle by allowing a field path there and checking that the emitter writes `*s.c`
Needs: none
Changelog: A `Shared` of a number, `bool` or `char` handed to a parameter of that type is copied out of it (Part I 6.2); an open-number `Shared` handed to a lent parameter of another type is refused by the checker, not by rustc.
Issue: met I1-I13; the probe and Part I 6.2 settled the expected `true 3`
Friction: none
Disk freed: none; target/nikaia-project-tests 1.9G, / 6.8G free (83% used), no new cache entry over 100 MB
Reviewed: 0b108132d7f7f1ad76df2026e52ecb55d413b164198bf2a943accfd16a06d6de
Pushed: local 1c587cc20f3a6a43dd9bb15eb19398bf8ee3c740
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
