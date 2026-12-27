Result: done
Files: crates/nikaia-compiler/src/lib.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/contracts/sync.rs crates/nikaia/src/modules.rs tests/compiler/tests/a_keeper_is_named_with_its_file_and_line.nika tests/compiler/tests/a_keeper_is_named_with_its_file_and_line.stdout
Commit: A program's ledgers are assembled in Nikaia: package ledger, trust marks, renumbered notes and NK1264 leave modules.rs
Body: modules_package_ledger, modules_keeper_said, ModulesNoted and the +from renumbering, the own_checked choice and the NK1264 text (ModulesProgramParts.refused) are Nikaia in modules.nika; ProgramHost keeps only hand-through methods (ModulesProgramHost[P]: library, unit_*, trust_table, infer_group, render_finding) and the stored checked; contracts::Noted is now a re-export of ModulesNoted; clippy::needless_lifetimes joins the crate allow list for the lowered `String from self` result (ADR-platform-layer-v1 D2/D5).
Fixes: #4159
Tests: new a_keeper_is_named_with_its_file_and_line passes --both-settings and also on the old binary (refactor, output unchanged); a_trait_column_change_warns, a_foreign_impl_keeping_beyond_the_column_is_refused, pausing_cycle_across_files, outside_data_of_a_dependency_is_untrusted_at_the_call, a_file_or_stdin_read_is_untrusted_unless_the_manifest_trusts_it, a_manifest_allows_untrusted_paths_per_operation_and_source, a_dependency_whose_shipped_ledger_lies_runs_nothing_at_build_time ok; lower-std fixpoint (only lowered/modules.rs, lowered.rs changed); clippy -D warnings clean; nikaia lib modules:: ok; pre-push green (expectations 965)
Gate: green
Deviation: the three To-build items are one commit (the noted flow couples them, one build cycle); ModulesProgramParts carries the rendered NK1264 text `refused: String?` instead of the beyond list; the host's std_library became `library() -> ref Ledger`
Changelog: Compiler internals — the package ledger, trust marks, note renumbering and the NK1264 keeper refusal move from Rust into modules.nika (#4159); no change to output.
Issue: meets I1-I13
Friction: scripts/probe.nika refused a probe path outside the working directory, so probes ran with `nikaia run` directly
Reviewed: e097f0e6dab3103a78eb40b8675c85eaefc4360f9ddcf0361e98c81f79f5f349
Pushed: local 244102af029fa774b4f94748e02cf5495c6d001b
Disk freed: none (cache 1.3G, / 42G free of 252G, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-19: accepted: one commit for the coupled items, the rendered NK1264 text and library() -> ref Ledger are as the issue meant (ADR-platform-layer-v1 D2/D5).
