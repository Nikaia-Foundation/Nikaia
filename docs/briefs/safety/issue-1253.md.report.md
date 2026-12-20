Result: done
Pushed: local 726bdfbe 4909dce0 7297b580
Body: three commits. 726bdfbe adds tests for html::Raw: refused, html::is_plain guard, [allow] untrusted-markup. 4909dce0 makes db::raw a raw sink in prover_raw_sink (kind sql, guard db::is_identifier) with SQL note and help (Fixes #1253). 7297b580 fixes a defect: prover_a_property_callee read path-call properties only from the std ledger, so `throw ... if !db::is_identifier(x)` proved nothing. prover_passes now adds a dependency's pure bool free functions (ADR-381 D1). The same commit gives db::is_identifier a by-value String (`ref String` drew NK1261 in every consumer). The db test's guard case passes only with 7297b580, so the order of the three commits matters only within the batch.
Tests: new the_text_of_db_raw_is_a_raw_sink, the_markup_of_html_raw_is_a_raw_sink and a_guard_on_a_package_predicate_proves_it_after, all green --both-settings. On the unfixed compiler (d53a603e) the db and guard tests FAILED (NK1300 "not a comparison of whole numbers"). The html test passed there: html::Raw was already a sink. 39 touched NK1308/is_plain/ADR-381 tests passed, 0 failed. packages/db tests: 4 passed. fmt and pre-push green.
Gate: green
Deviation: the issue says a part of type number, float, bool or enum proves a db::raw part. Only whole numbers (whole_lets → scope.ints) and literal-arm matches are admitted; float, bool and enum parts are not built.
Found: a bool part draws NK1308, a false refusal. Probe: `let name = io::read_line()?` then `let b = name == "x"` then `db::raw(f"select {b}")` gives warning[NK1308] outside data at a raw sink. It should be clean: the value is true/false, and #1253 says a bool proves the part. Suspected: raw_sink_outside in prover_walk.nika. whole_lets in check_core_stmt.nika records only whole-number lets; checking that a bool-typed let set reaches the scope would settle it.
Found: a float part draws NK1308, a false refusal. Probe: `let name = io::read_line()?` then `let f = text::parse_f64(name) ?? 0.0` then `db::raw(f"select {f}")` gives warning[NK1308]. It should be clean: #1253 says a float proves the part. Suspected: raw_sink_outside in prover_walk.nika with whole_lets in check_core_stmt.nika (only whole numbers are tracked).
Needs: none
Changelog: db::raw is a raw sink (NK1308): outside text in it is refused unless guarded by db::is_identifier or allowed by `untrusted-sql = true`; a guard on a dependency's pure bool function now proves it after.
Issue: broke I7: item 1's guard case needed the prover to read a dependency's property (not only std's); the issue named no such cause, and db::is_identifier's `ref String` drew NK1261 in consumers.
Owner: none
Comment: none
Friction: a standalone `nikaia check` of a compiler .nika timed out; the lower-std build cycle was the only way to check it.
Disk freed: none; target/nikaia-project-tests 1.3G, / 13G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
