Result: done
Files: crates/nikaia-std/src/error.rs crates/nikaia-std/src/task.rs tests/compiler/tests/detached_join_error_full.nika tests/compiler/tests/detached_join_error_full.stdout
Commit: A detached task on the pool keeps where it started and arrived in error.full() (Carried crosses the trace and the crossings)
Body: At user-parallelism yes a detached task in the opaque channel lowers to task::BoxedTask, whose error crosses threads as Carried; Carried::from_box kept only the raise site (raised_origin), so the crossing started_paused recorded in the task was dropped, and raised_at rebuilt a tail with no crossings, which arrived() then had nothing to mark (traced in task.rs Carried::from_box/into_box and error.rs raised_origin/raised_at). Now error::raised_site takes the sendable part of the envelope (origin, trace, crossings) as CarriedSite, and raised_at puts it back, so join and join(within:) print "started at waited / arrived at waited" at both settings (Part I 7.1, ADR-async-v7 D23). The failures that joined the error (secondary, others) are not Send and still stay behind, as before. Rust changed: crates/nikaia-std/src/error.rs and task.rs (std task runtime, existing Rust; for #557 / #125).
Fixes: #2803
Pushed: local ce6f84fbb99e3a65b6e2716e2fa3aa1f384808e2
Tests: new tests/compiler/tests/detached_join_error_full (h.join() and join(within:, on_timeout: Cancel)), --both-settings: FAILED on the unfixed std (the settings disagree, yes lacks the started/arrived lines of both), ok with the fix; both settings green for a_fatal_error_passing_a_groups_catch_keeps_its_site async_fail_crossing_trace async_fail_crossing_two_tasks async_fail_crossing_uncaught async_start_not_deferred error_the_boxed_channel_keeps_sites_and_what_joins_it error_with_the_trace_switch_the_note_is_gone the_log_escapes_untrusted_text a_group_catch_prints_the_full_form_with_what_joined async_fail_leaving_throw_leads; cargo build, cargo fmt --all, clippy --all-targets -D warnings, pre-push green; tests/compiler/nikaia.proofs was rewritten by the test runs and is left uncommitted
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Errors: a failure that crosses from a detached task on the pool keeps its "started at" and "arrived at" lines and its trace in error.full() at user-parallelism yes, as at no
Issue: broke I7: the Found named no cause and suspected FailingTask/started_paused, while at yes the task lowers to BoxedTask and the start site was recorded but dropped by Carried; rules-gap: the Found cited ADR-async-5, an archived ADR whose citation pre-push's adr-refs refuses, instead of ADR-async-v7 D23
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests absent, 13G free on /, no new cache entry over 100 MB)
Reviewed: 6e31229be0841ec1f6e2f8c6255e7d643d47f6fac2f926d080996a6d5b541acf
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
