Result: done
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs tests/compiler/tests/binary_search_of_text.nika tests/compiler/tests/binary_search_of_text.stdout
Commit: A list of text searched by halving compares its elements as text
Body: `v.binary_search(k)` on a `Vec[String]` (lowered `Vec<&'static str>` for a literal list, `Vec<Text>` for owned text) handed rustc the key as `&str`/`&&str` where `binary_search` wants `&T`, so rustc refused it (NK1343). Cause traced: the checker's `text_in_lists` fact (`check_core_method_resolved`, check_core_method.nika) covered only `contains`; now `Vec::binary_search` sets it too, and `emit_core_calls.nika` emits that call as `{ let items = &v; let at: &str = &k; items.binary_search_by(|item| AsRef::<str>::as_ref(item).cmp(at)) }.ok().map(|at| at as i64)`, the way `contains` already goes through `nikaia_std::list::contains`. No new Rust written by hand. Probe from the issue now prints 3 and 2 (exit 0): with two equal "b"s Rust answers position 2, and Part I 4.5 plus the `Vec::binary_search` contract promise only "the position of an element equal to value", so 2 is right.
Fixes: #2389
Pushed: local 9eea8b9b8ff1f6c29fde8267df8a1efe26bd132a
Tests: new tests/compiler/tests/binary_search_of_text (literal, view, owned and field keys; literal and owned lists; i64 list) FAILED on $NIKAIA_OLD (4x NK1343 rustc) and passes --both-settings on the new build; binary_search_finds_and_misses, binary_search_needs_the_order, a_search_after_a_sort_owes_nothing pass --both-settings; lower-std fixpoint stable (second build + lower-std, lowered diff unchanged); cargo fmt, clippy -D warnings, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A list of text searched by halving (`names.binary_search("b")`) no longer fails in rustc: its elements are compared as text, whatever text the key is (#2389).
Issue: wrong I5: the Found expected the probe to print 1, but the list ["a","b","b"] holds "b" twice and Part I 4.5 promises only the position of an equal element; Rust answers 2, which is correct
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G, / 17G free)
Reviewed: e34b84e1e810209952321f2cdaf3c589c1bf2a5afbc382e7a9b4de1d4f03127b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
