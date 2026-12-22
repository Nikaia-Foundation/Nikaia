Result: done
Body: The checker records each give and reuse as a fact `narrated` (start byte, text) at the four sites that decide them: a grown cut given its source (check_core_stmt_given_cut, owned sources only: a copied view narrates nothing), `x = x.replace(..)` (replaced_assigns), a replace at a let's last use (replaces_at_last_use_said) and a replace on a replace's result (replaced_in_place). tether.nika's `narrated_lines`/`reuses_report` print them after the `--tethers` report as `FILE:LINE: rest takes the buffer of line`; lsp.nika answers `textDocument/inlayHint` with one hint per line at its end and offers `inlayHintProvider`. Rust added (plumbing at the existing Rust boundary, for #557/#125): project.rs `ExplainHost::propagation` (the sharing branch's walk, moved out and shared with tethers), the tethers branch appends `reuses_report`, `LspHost::narrated` impl and `checked_unit` (definition's body made generic, shared by definition and narrated).
Pushed: local a53a5b6761764776552845ed91e789450f29c846
Tests: new tethers_narrate_gives_and_reuses and lsp_inlay_hints pass, both FAILED on $NIKAIA_OLD (76e5c81f6927); lsp_definition, lsp_diagnostics (3), lsp_diagnostics_unopened, lsp_diagnostics_unsaved, lsp_lifecycle re-blessed (only the initialize answer gains inlayHintProvider); a_changed_cut*, a_changed_trim*, text_replace*, a_source_read_after_its_changed*, a_local_tree_is_built_in_the_block (--sharing) pass --both-settings; cargo test -p nikaia --lib project:: ok; clippy, fmt, pre-push green; lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `--tethers` names each cut that takes its source's buffer and each `replace` that works in a buffer already there, one `FILE:LINE:` line per site (`rest takes the buffer of line`, `replace works in the buffer of t`), and the language server shows the same text as an inlay hint at the end of that line (ADR-text-reuse-1 D5).
Issue: complete
Friction: none
Disk freed: none (cache target/nikaia-project-tests 1.7G, / 8.9G free of 252G, no new entry over 100 MB)
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered/lsp.rs crates/nikaia-std/src/compiler/lowered/tether.rs crates/nikaia-std/src/compiler/lsp.nika crates/nikaia-std/src/compiler/tether.nika crates/nikaia/src/project.rs tests/compiler/tests/lsp_definition.stdout tests/compiler/tests/lsp_diagnostics.stdout tests/compiler/tests/lsp_diagnostics_unopened.stdout tests/compiler/tests/lsp_diagnostics_unsaved.stdout tests/compiler/tests/lsp_lifecycle.stdout tests/compiler/tests/tethers_narrate_gives_and_reuses.nika tests/compiler/tests/tethers_narrate_gives_and_reuses.stdout tests/compiler/tests/lsp_inlay_hints.nika tests/compiler/tests/lsp_inlay_hints.stdout
Commit: --tethers and the language server narrate each give and each in-place replace (ADR-text-reuse-1 D5)
Fixes: #2514
Reviewed: a449a542055c18eb7e38302b69a5459747d7e485881115f5f29efa5d93131ad3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
