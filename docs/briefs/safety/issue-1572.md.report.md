Result: done
Files: tests/compiler/tests/an_index_on_an_http_query_value_is_refused.nika tests/compiler/tests/an_index_on_an_http_query_value_is_refused.stderr
Commit: Test: an index on an http query value is refused with NK1302 (ADR-396 D1)
Body: The last test #1572 asks for (To build 4: an index over an http query value). The other items were built by earlier runs ("An index reached by outside data and not proved is refused with NK1302" and the D4/D5 commits): the probe is refused at the call, builds with `< 12` and --bounds shows it proved, warn is tested, a constant-only index keeps NK1207. Site count (To build 5): 0 NK1302 sites in `lower-std --bounds` (crates/nikaia-std/src/compiler, 0 outside rows) and in `check --bounds` of examples/ and the packages' non-solver files plus logic's sv_ask (the only logic file reading std::env), logic's rod and its test; the only outside rows there are NK1303 operations in examples/http and hello-http (ADR-396 D8, out of this issue's scope, §4). No unproved-claims = "warn" in any manifest.
Fixes: #1572
Pushed: local fc5bcf375fa3b529d06525c10d29b2349518cb3b
Tests: new test blessed and passing on target/fast/nikaia built from HEAD 06fb8cd0f; its fails-before run does not apply (it tests a refusal already on develop, no compiler change); probe run by hand: NK1302 at month_name(month) naming 12; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I3: the Files section names crates/nikaia-std/src/tools/, which has since moved to crates/nikaia-std/src/compiler/; broke I5: the http test names `Request::query`, which std does not have (it is `http1::Head::query`)
Owner: none
Comment: none
Friction: the check --bounds of each packages/logic/src file runs about 4 minutes (the whole package re-proved per file), so a site count over packages/ by file passed the 10-minute background limit twice; a package-level `check --bounds --project` would count it in one run
Disk freed: none (project-tests cache 349M, disk 14G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: 0d7b4f4138a27020369ef6cb45a36b99c3f79b75c0d145b0226f4b12174011eb
