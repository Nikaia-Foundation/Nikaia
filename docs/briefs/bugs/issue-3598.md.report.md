Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/tether.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/tether.rs crates/unsafe/tether/src/lib.rs tests/compiler/tests/known/an_optional_buffer_the_result_views_is_kept.nika tests/compiler/tests/known/an_optional_buffer_the_result_views_is_kept.stdout tests/compiler/tests/an_optional_buffer_the_result_views_is_kept.nika tests/compiler/tests/an_optional_buffer_the_result_views_is_kept.stdout tests/compiler/tests/an_optional_buffer_opened_by_a_fallback_is_kept.nika tests/compiler/tests/an_optional_buffer_opened_by_a_fallback_is_kept.stdout tests/compiler/tests/a_text_call_result_of_a_by_value_parameter_is_refused.nika tests/compiler/tests/a_text_call_result_of_a_by_value_parameter_is_refused.stderr 
Commit: An optional buffer a call hands back is kept where the result views it; a call result that borrows its argument is no buffer
Body: is_a_buffer counts T? (tether.nika); KeepPlan.optional_puts, emitter rebinds the kept Option with .as_deref() (buffers.nika, emit_stmt.nika); impl Viewed for Option<B> (crates/unsafe/tether); `made(w) ?? "lit"` / `?? return` opens the buffer (optional_buffer_opened, is_the_buffer Coalesce); a_call_buffer skips a callee whose contract borrows an argument, so `resolved(n.tag)` (String or String?) is refused NK2302 instead of rustc's NK1343.
Fixes: #3598
Tests: an_optional_buffer_the_result_views_is_kept, an_optional_buffer_opened_by_a_fallback_is_kept, a_text_call_result_of_a_by_value_parameter_is_refused pass --both-settings and fail on HEAD (NK1343); pre-push green but expectations 980/982: a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again red on HEAD too; lower-std fixpoint stable; clippy, fmt, check-unsafe-crates (miri) green
Gate: green
Deviation: the keep holds the Option and hands back &Option<B>, which the emitter rebinds with .as_deref(), not Option<&B> as the decision says: Keep::put_viewed needs no second form, Option<B>: Viewed is enough
Found: needless frame keep for a cut of a buffer cloned into a list: `rests.push((n.strip_prefix("x") ?? continue).clone())` with `let n = named(t)` lowers to `let n = __keep_frame.put(named(text));` on HEAD (9832c489) too, should be a plain let since the clone leaves nothing viewing n; cost only, suspected buffers.nika copy recognition (clones_text/copies_text not seeing through Coalesce), seen in lowered/prover_walk.rs prover_std_ensured
Needs:
Changelog: An owned `String?` a call hands back is kept where the returned value views it (#3598), and a text call result that may be a view of a by-value parameter is refused (NK2302) instead of failing in rustc.
Issue: broke I5: the probe prints `none` then `<!bbb>`, not `<bbb>`: made("!bbb") is "!<!bbb>" and strip_prefix("!") leaves "<!bbb>"
Friction: miri was missing for the updated nightly; check-unsafe-crates failed until rustup component add miri rust-src
Disk freed: none, cache 1.3G, 27G free, no new entry over 100 MB
Reviewed: 8a474db60eb7b3d0ff2a83a90492400270724138acd600b4e4f9603db2435045
Pushed: local 8e596638231be3c2384f5e8baee3a3e69fc206e2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-20: accepted (the Deviation is equivalent: the kept Option rebound with .as_deref() gives the Option<&B> the decision names, and Option<B>: Viewed spares a second put form; the Found is filed as #4327; the two red expectations are the red lane's, fixed forward in 0c823dc6f)
