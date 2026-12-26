Result: partial
Files: crates/nikaia-compiler/src/bounds_shape.nika crates/nikaia-compiler/src/bounds_frame.nika crates/nikaia-compiler/src/bounds_rules.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_report.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_frame.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_report.rs crates/nikaia-compiler/src/lowered/bounds_rules.rs crates/nikaia-compiler/src/lowered/bounds_shape.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/bounds.rs crates/nikaia/src/bounds_report.rs tests/compiler/tests/an_index_resting_on_a_pub_field_another_package_may_write_names_it.nika tests/compiler/tests/an_index_resting_on_a_pub_field_another_package_may_write_names_it.stdout
Commit: The --bounds report names the pub field another package may write where a rule over it would prove the index
Body: `rules_candidates` takes `opened` and returns the `pub` fields of `pub` types it left out; only for the `--bounds` report, when some index stayed unproved, a second book-less walk (`proven_opened`, under `proofs::apart`) runs with them opened; an index proved only there reports "a rule over `Shelf.counts`, `Shelf.names` would prove it, but another package may write them ... (ADR-prover-found-facts-v1 D3)". The build's own walk passes `opened: false` and is unchanged.
Part: #4009
Tests: new an_index_resting_on_a_pub_field_another_package_may_write_names_it passes both settings (old binary f97f5a74b prints the D14 reason there, so it fails); `check --bounds src/libraries.nika` (315 files) byte-identical old vs new; clippy -p nikaia, -p nikaia-compiler green; lib bounds:: ok
Gate: green
Deviation: items 2-4 (the NK warning behind `warn`, own packages with it on, the switch to an error) not built: no NK code block is reserved for #4009 in the brief or docs/supervisor.md
Found:
Needs: supervisor decision: reserve an NK warning code for #4009 item 2 (warn at an index resting on a `pub` field of a `pub` type another package may write)
Changelog: The `--bounds` report names the `pub` field: an index a rule over a `pub` field of a `pub` type would prove, in a library, now says so and names the field (ADR-prover-found-facts-v1 D3) instead of an unbounded parameter's reason.
Issue: meets I1-I13; item 2 asks for "a new NK code from a block the supervisor reserves" but none was reserved, so the order could not finish
Owner:
Comment: #4009 Item 1 built (report names `Shelf.counts` at probe line 16); item 2 waits for a reserved NK code; the warning can read the same `opened` map `proven_opened` returns.
Friction: `nikaia fmt` rewrites HEAD's bounds_rules.nika (761 diff lines), bounds_proven/report (~55 each): the bounds_* files are not in current fmt style, so the edits were made unformatted to keep the diff to the change
Disk freed: none; target/nikaia-project-tests 448M, / 46G free of 252G, no new cache entry over 100 MB
Reviewed: bb4ae9c2b7a433b3cefc91ee77d65ccc121736f760268ba14054cd880efa4de9
Pushed: local 6672434beca1b8bccf55b797d3a7d20801ea46b1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-19: accepted as partial; NK1316 reserved for item 2 (comment on #4009), #4009 stays ready for items 2-4
