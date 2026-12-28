Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered/prover_calls.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/known/a_key_looked_up_in_a_cloned_library_set_reaches_no_result.nika tests/compiler/tests/known/a_key_looked_up_in_a_cloned_library_set_reaches_no_result.stdout tests/compiler/tests/known/from_on_a_built_result_names_where_its_views_point.nika tests/compiler/tests/known/from_on_a_built_result_names_where_its_views_point.stdout tests/compiler/tests/a_key_looked_up_in_a_cloned_library_set_reaches_no_result.nika tests/compiler/tests/a_key_looked_up_in_a_cloned_library_set_reaches_no_result.stdout tests/compiler/tests/from_on_a_built_result_names_where_its_views_point.nika tests/compiler/tests/from_on_a_built_result_names_where_its_views_point.stdout
Commit: fix: a written `from` on a built result, and a key a cloned path-typed set only looks up, reach no view (Fixes #4493)
Body: Two causes. text_tiers `hb_fn` made every result with a written `from` a view (#1327 rule), so a struct, list or tuple built from the parameter was refused as "of its own" (NK1104); now a body whose every way out is a literal is a value holding the views, as with an inferred source (ADR-views-v5 D8, D16). views' result-source walk typed an untyped `let` through `tier_written_type`, which refuses path names (`collections::BTreeSet`), so `rsrc_method` treated `contains`/`remove(name)` on the clone as storing `name` (NK1335, NK1343, rustc E0106); new `rsrc_found_written` types a path-named generic. lowered/prover_calls.rs loses a needless `'a` as a result of the more precise reach.
Fixes: #4493
Tests: both known tests failed on the pre-fix binary (NK1104; NK1335) and pass now in both settings, moved by `nikaia test --known`; issue probes a/b/c pass; filters from 154, view_ 229, lent 205 ok; lower-std fixpoint stable; clippy clean; pre-push green (expectations 977)
Gate: green
Deviation: none
Changelog: A result declared `-> T from p` that is a struct, list or tuple built from `p` compiles, and a key that a cloned `collections::BTreeSet` only looks up or removes no longer counts as reaching the result (#4493).
Issue: wrong I7: the cause lies in text_tiers.nika `hb_fn` (written `from` forced a view) and in views.nika's rsrc walk (an untyped `let` of a path-named type got no type), not in keeps.nika / emit_function.nika
Friction: `nikaia fmt` on text_tiers.nika rewrites 270 lines of older code beyond the hunks, so HEAD's copy was restored and the edits reapplied by hand (#4100)
Disk freed: 0; target/nikaia-project-tests 3.4G, / 5.2G free (93%), no new cache entry over 100 MB
Reviewed: a66b3349428e28f63cfc023250f561a0bf6cd357a8333db6380130cec6876833
Pushed: local 743ecdb4645af0b4515210380fe474e82b2fad1a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
