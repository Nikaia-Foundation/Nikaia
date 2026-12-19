Result: done
Files: crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/emit_core_reads.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_flow.rs crates/nikaia-std/src/compiler/lowered/emit_core_reads.rs tests/compiler/tests/a_catch_over_a_nested_failure_matches_a_struct_error.nika tests/compiler/tests/a_catch_over_a_nested_failure_matches_a_struct_error.stdout
Commit: A struct error matched in a catch over a nested failure builds, and the failing argument stays inside the catch
Body: Two defects behind one probe. (1) emit_core_flow.nika: a catch over a nested failure whose one error is opened (`opened_as`, `opened::<Bad>`) was still marked boxed by the #1242 block (outer callee's channel), so `match error` was written as over a box (`holds::<Bad>(&*error)` on a bare `Bad`: rustc "cannot be dereferenced", "mismatched types"); the #1242 block now skips an opened handler. (2) emit_core_reads.nika `emit_core_hold_viewed_arguments`: under a `catch`, an argument made for the call was bound before the statement as `let __nikaia_held_0 = g()?;`, so its failure left past the handler (rustc "`?` couldn't convert the error to `Thrown<IoError>`"); a failing argument now stays inside the catch (its keep put still holds it). Probe `fn main() throws { let v = f(g()) catch { match error { Bad { part } => println(part), else => println("other") }; return }; println(v) }` now prints `x` (Part I 7.1, ADR-357 D1; `g() catch` alone already printed `x`), and keeps the checker's own unreachable-`else` warning, same as `g() catch`.
Fixes: #2774
Tests: new tests/compiler/tests/a_catch_over_a_nested_failure_matches_a_struct_error (fails on $NIKAIA_OLD with 6x NK1343, passes now); --both-settings --filter catch 35 passed; filters a_view_of_an_indexed_or_caught_call_result_is_held, words_from_a_temporary, match_error_else_throws_on, a_result_built_from_structs_of_views_gets_lifetimes, a_view_of_a_kept_text_parameter_suggests_a_copy, a_with_over_a_clone_takes_a_list_of_literals, an_optional_text_read_through_a_default_is_lent, error_ (24) all pass; lower-std fixpoint stable; cargo check nikaia-std --features compiler, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A struct error matched by a pattern in the handler of a catch around a nested failing call (`f(g()) catch { match error { Bad { part } => ... } }`) builds and runs; before it was an internal compiler error (NK1343).
Issue: wrong I7: member_of / error_kind was not the cause (member_of returned `Bad`); the handler was marked boxed by the #1242 own-boxed-call block after opening, and emit_core_hold_viewed_arguments hoisted the failing argument out of the catch
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests absent here; / has 14G free; no new cache entry over 100 MB)
Reviewed: fd64d153a6afa98ce03ec2ebe8e6d53b84b8bc1b90e4e051521aa270ff80a0e6
Pushed: local e9cf2f672dae53a7f37a43cdc2e2c1f950e1bee9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
