Result: done
Files: benches/yaml/README.md
Commit: benches/yaml: the table at d353fcb9, load large 3,924 million and events large 2,311 with checks off
Body: Two commits: `yaml: text() hands back a double-quoted scalar's decoded value as the scalar holds it, not a copy` (text() returns `s.value`, its contract now `keep s`; load scalars 99.08 M -> 98.98 M, large 3,928.2 M -> 3,923.7 M Ir, checks off, outputs byte-identical; bounds.stdout re-recorded, its lines shift by one and HEAD already proved 83 operations, not 81) and this table, by `NIKAIA=$NIKAIA_OLD nikaia run benches/yaml/bench.nika` (10 MB), with the summary paragraph's ratios. `block` was checked and left alone: its result drops each line's indentation and chomps, so it is not a cut of the input; every block scalar of the inputs is multi-line folded.
Fixes: #2417
Pushed: local 23f0d05f82b2869cda676226566e16559fab2e3a
Tests: packages/yaml `nikaia test` 36 passed, 2 failed: `bounds` (stale on develop, recorded 81 proved where HEAD proves 83; re-recorded, green) and `facade` (cargo cannot resolve `pin-project-lite ^0.2.9`, versions 0.2.17/0.2.18 yanked, offline; the yaml change is not involved); tests/compiler --both-settings: yaml_and_lowering_from_no_book_give_the_committed_contracts (red until benches/lowering's contracts were rebuilt, now green), packages_yaml_reaches_its_book_fixpoint_in_one_build, an_inner_scan_from_a_named_start_keeps_its_indexes_proved, match_moves_a_field_of_a_let_bound_to_an_owned_parameter green; bench outputs byte-identical across all programs.
Gate: green
Deviation: events.off counts +36 to +68 Ir on small, deep and scalars after the text() commit (events never calls text()); callgrind per function puts all of it in libc's startup strcmp/strncmp (binary layout), and load deep +22 likewise; against the issue's starting table every events and load row is lower.
Found: none
Needs: none
Changelog: yaml: `text()` no longer copies a double-quoted scalar's decoded value; its result keeps the scalar (breaking). The bench table: events 0.56-1.01 and load 0.67-1.05 times saphyr with checks off.
Issue: complete
Friction: packages/yaml's `facade` test fails offline on a yanked `pin-project-lite` (0.2.17, 0.2.18), not this change
Disk freed: deleted benches/lowering/target and the scratch bench builds; target/nikaia-project-tests 3.6G, / 15G free; new entries over 100 MB: yaml-facade/debug 1839 MB, rlib/df8bcfe6 723 MB, rust-library-user/a39eb282 945 MB
Reviewed: df07ba1ed4a3acd2b176c7292b59a3d5bc3851451d17a3db84e380b6fb8f53ba
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
