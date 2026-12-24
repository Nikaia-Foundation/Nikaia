Result: partial
Files: benches/perf.baseline
Commit: perf.baseline: record check.drive's output, four more indexes proved
Body: check --bounds benches/compile/drive.frozen proves 362 of 434 indexes where origin/develop proves 358 (starts[i], ends[i], starts[j], ends[j] at lines 4403-4409), with nothing lost; only the row's recorded output digest changes, not its count.
Pushed: local b29e05e2438e7c9df82822e411b2bc54eba36773
Tests: perfgate --digests green; it project::a_second_project_links_the_std_the_first_one_built passes alone (1 passed). check.drive's instruction count not measured (CI counts it). Full suite not run.
Gate: green
Deviation: none
Found: cargo test -p nikaia --test it, run whole with NIKAIA_CACHE_LIMIT=2G and the cache full, failed project::a_second_project_links_the_std_the_first_one_built once (suite of 4a856f417e, project.rs:815, the first build's std rlib under target/nikaia-project-tests/rlib/e0a26771.../debug/build/ is gone after the second: left None); `cargo test --profile fast -p nikaia --test it -- project::a_second_project_links` passes; it should pass in the whole run too (the test's own claim, ADR-002 D4); suspected: another test's build prunes the shared cache to the limit between the two builds (check: run the whole binary with a larger limit)
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: e9d3862c665c921f1e6b3e2b317c0633535cdc9dbd8afa0e22d633e474926f95
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
