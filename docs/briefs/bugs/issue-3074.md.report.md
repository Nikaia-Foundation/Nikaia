Result: done
Files: crates/nikaia-std/src/compiler/check_fields.nika crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/emit_core_places.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_fields.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/emit_core_places.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs tests/compiler/tests/safe_text_walk_of_an_option_counts.nika tests/compiler/tests/safe_text_walk_of_an_option_counts.stdout
Commit: `?.scalars` and `?.graphemes` of a `String?` are a `Seq?`, and `?.count()` on it is an `i64`
Body: Probe `fn f(label: String?) -> i64 { return label?.scalars?.count() ?? 0 }` (same with `graphemes`) gave NK1245 at 1b554ebd6; it should count like `label.scalars.count()` (ADR-320 D3, D9; ADR-279 D13). Three causes, all traced: check_fields a_safe_field typed only `?.bytes` of a text (now `scalars`/`graphemes` too, through check_core_places_a_named_field); check_core_call_on check_core_a_safe_call lent a `Seq?` receiver (`.as_ref()`, rustc: `count()` on `&Chars`) and never recorded `counted` (no `as i64`): a sequence receiver is no longer lent and its `count` is recorded; emit_core_safe_field writes `.map(|it| it.chars())` / `.graphemes()`, and emit_core_method_call reads `counted` by `on_node`, which the `?.` path passes with a null receiver. The issue's suspect (emit_core_safe_method) was the place the lend showed, the decision is the checker's.
Fixes: #3074
Tests: safe_text_walk_of_an_option_counts (new) failed on $NIKAIA_OLD (NK1245 on `label?.scalars`, `label?.graphemes`), passes on the new binary; lower-std fixpoint held (md5 of my lowered files and lowered.rs unchanged after a second build and lower-std); 63 tests matching safe|nullable|optional|a_text_position|count_of green at both settings; clippy and cargo fmt green; pre-push: fmt, version, lowered-digest green, adr-refs red only on a_map_that_drops_entries_takes_owned_text_beside_views.nika:3 (ADR-282, not this change)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `label?.scalars?.count() ?? 0` and `label?.graphemes?.count() ?? 0` on a `String?` now run: the walks are typed `Seq?`, the option is lent and the count is an `i64`
Issue: wrong I7: the lend of the `Seq?` receiver is decided in check_core_call_on check_core_a_safe_call (`lent_reaches`), and the missing `as i64` comes from `counted` never being recorded on the `?.` path; emit_core_safe_method only writes what those facts say
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.7G, / 5.1G free, no new cache entry over 100 MB)
Reviewed: 93a129cfbd16f55fa2e7c434b64d86b637e6d1fca320e7ba0bcb143cd76292a2
Pushed: local 424aea53815435da4f9db6ceb4ed30e5744954ad
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
