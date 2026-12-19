Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/an_extend_with_a_lent_list_is_refused.nika tests/compiler/tests/an_extend_with_a_lent_list_is_refused.stderr tests/compiler/tests/an_extend_with_a_copy_of_a_lent_list_runs.nika tests/compiler/tests/an_extend_with_a_copy_of_a_lent_list_runs.stdout
Commit: The checker refuses Vec::extend with a lent list or a cut of one (NK1102)
Body: check_core_call_on_extended_by_a_view refuses `extend` of a lent list, `ref Array[T]`, `ref Vec[T]` or a cut `xs[a..<b]` whose elements are taken away (String, structs) with NK1102, whose help names `.clone()` (ADR-collections-v4 D3, D4); copy elements (i64) and a list whose own elements are non-text views (`reads.extend(given)` into `Vec[ref Expr]`, text_tiers.nika) stay allowed; a `Vec[String]` that D5 infers as `Vec[ref String]` still counts as holding text of its own, which is what made shape 1 reach rustc.
Fixes: #2701
Tests: an_extend_with_a_lent_list_is_refused (new, NK1343 three times on the unfixed binary de66110d3023, NK1102 three times now) and an_extend_with_a_copy_of_a_lent_list_runs (new) pass; `nikaia test --project tests/compiler --filter extend --filter lent --both-settings` 192 passed; lower-std fixpoint holds (same md5 both passes, no refusal); pre-push green, expectations skipped
Gate: green
Deviation: none
Found: `fn j(path: ref Vec[String]) -> String sync { let mut s: Vec[String] = []; s.push(path[0]); return s.join(" ") }` + `fn main() throws { let p: Vec[String] = [f"a{1}", "b"]; println(j(p)) }` gives NK1343 "cannot move out of a shared reference" today (same with `path: ref Array[String]`); it should give NK1131 as `ref Array[P]` of a struct does (Part I ownership: an element of a lent list is not the callee's to give away); suspected: the `text` exemption in the NK1131 element give-away check of check_core_leaves.nika (~line 433, `if text || ty.is_a_view() ...`), settle by dropping it for a `ref String` element bound into a `Vec[String]`
Changelog: Fixed: `xs.extend(ys)` with `ys` lent (`ref Array[T]`, `ref Vec[T]`) or a cut `ys[a..<b]` of elements that are not copied is now refused with NK1102 and a `.clone()` help, instead of a rustc error (NK1343).
Issue: complete; it cites ADR-collections-v3 D3, the record is now adr-collections-v4.md D3
Friction: the text view's internal name is `str` (TEXT_VIEW), so `is_a_view_of_a_string` (matches "String") misses `ref String` bindings; two 8-minute cycles went into tracing that
Reviewed: 1a57c4b11ad9f013efbb35157cb6d5deddb4f5528a184f39adb402274c7dadeb
Pushed: local d98a1d1fc794ba467ad806c2da6ba79ae404caf0
Disk freed: none; target/nikaia-project-tests 1.3G, 7.3G free on /, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
