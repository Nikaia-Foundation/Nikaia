Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/prover_walk.nika tests/compiler/tests/a_float_part_proves_db_raw.nika tests/compiler/tests/a_float_part_proves_db_raw.stdout
Commit: A float part of a raw sink is proved: its text is a number (ADR-raw-sinks-1 D2)
Body: ADR-raw-sinks-1 D2 item 2 names a float among the types that cannot carry an attack, but the prover's `worded` set (#2633) took only bool and unit-variant enums. Traced: `raw_sink_few_words` (prover_walk.nika) now also accepts f64/f32, and the checker's `whole_lets` (check_core_stmt_let, check_core_stmt.nika) also records float lets, so an inferred `let f = text::parse_f64(name) ?? 0.0`, a written `let g: f64`, a call returning f64 and a pub fn's f64 parameter all prove the part. The text itself still warns. Every other reader of `whole_lets` filters by type, so the new f64 entries change nothing else.
Fixes: #2634
Pushed: local 203b82ec29cba1ac04469e5e289d586b2d218723
Tests: new tests/compiler/tests/a_float_part_proves_db_raw (--both-settings) failed on $NIKAIA_OLD (NK1308 on f, g, r, ratio(name), at), green on the new build; a_bool_or_a_fieldless_enum_part_proves_db_raw green --both-settings; lower-std fixpoint stable (lowered.rs digest the same after the second run); cargo fmt --all --check clean; pre-push green except adr-refs, red on three ADR-async-v6 citations in async_*.nika tests I did not touch; clippy not run (the only Rust change is a lowered string comparison)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A float in a raw sink's text no longer draws NK1308: `db::raw(f"select {f}")` with `f` parsed by `text::parse_f64` shows only a number, so outside input cannot shape the SQL through it (ADR-raw-sinks-1 D2).
Issue: complete
Owner: none
Comment: none
Friction: pre-push adr-refs is red on develop from tests/compiler/tests/async_diamond_lends_every_read.nika, async_one_reader_lends_the_value.nika and async_task_and_main_line_both_read.nika, which cite the archived ADR-async-v6
Disk freed: none
Reviewed: 75aa5f95b9ccc116d292710049922e858a6d0c2677fce95c86ac7e04a5f08956
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
