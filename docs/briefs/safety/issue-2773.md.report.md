Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prove_run.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/prove_run.nika crates/nikaia-std/src/compiler/prover_walk.nika tests/compiler/tests/a_markup_part_from_outside_through_a_parameter_is_checked_at_the_site.nika tests/compiler/tests/a_markup_part_from_outside_through_a_parameter_is_checked_at_the_site.stdout tests/compiler/tests/a_raw_sink_parameter_in_a_function_that_does_not_throw_stays_refused.nika tests/compiler/tests/a_raw_sink_parameter_in_a_function_that_does_not_throw_stays_refused.stderr tests/compiler/tests/an_sql_part_from_outside_through_a_parameter_is_checked_at_the_site.nika tests/compiler/tests/an_sql_part_from_outside_through_a_parameter_is_checked_at_the_site.stdout
Commit: Under raw-sinks = warn a part from outside that reaches html::Raw or db::raw through a parameter is checked at the site, for every call, unless every call proves it (ADR-raw-sinks-1 D7)
Body: Reproduced on HEAD 46c0795bc ($NIKAIA_OLD): `fn page(name: String) -> html::Raw throws { return html::Raw(f"<p>{name}</p>") }` called with `cli::args().nth(1) ?? "<b>"` warned NK1308 at the call and printed `<p><b></p>`; ADR-raw-sinks-1 D7 (text added under #2773) says the site is checked for every call. Cause traced: prover_walk.nika raw_sink_checked_parts kept a check only for a finding at the sink, while raw_sink_part reports a parameter's outside origin at the caller (raw_sink_through). Fix: pass 2 records each html::Raw/db::raw part that reads a parameter (raw_sites), each call that hands it an unproved part with its NK1308s (raw_calls) and each call that hands it a parameter of its own caller (raw_relays); after every body, raw_sink_carried_checks keeps each site some call reaches unproved in raw_paths (so the emitter throws NotPlain / NotIdentifier there), and where the site's function does not throw (or a lambda) adds raw_sink_unchecked_note to the callers' findings, which keeps them NK1308 under warn. A site every call proves draws no check. Now the probe prints `Error: a part of html::Raw is not plain text: <b>`.
Fixes: #2773
Tests: three new tests/compiler/tests programs (markup through a parameter and through a second function, plus a callee only called with proved values that stays unchecked; db::raw through a parameter; a non-throwing callee stays NK1308) green under --both-settings on the new binary and all three failed on $NIKAIA_OLD; `nikaia test --filter` raw_sink, raw_sinks, not_plain, not_identifier, pub_parameter, process_run, anywhere, root_, html, markup, sql, outside all green; lower-std fixpoint (lowered.rs identical after the second run); cargo clippy --all-targets -D warnings clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A part from outside that reaches html::Raw or db::raw through a parameter is checked where the value is made under raw-sinks = "warn" (throws html::HtmlError::NotPlain / db::NotIdentifier), for every call, unless every call proves it; in a callee that does not throw it stays NK1308, refused.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 2.5G, / 4.9G free, no new entry over 100 MB)
Reviewed: 0cd82a6dabcc8b3000479d45362f4ef3cd7a534f7bb592b9a8e994af60fb29ae
Pushed: local c8be9405304ffce74f3ff3351ebfcd810ba990c7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
