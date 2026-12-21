Result: done
Files: crates/nikaia-std/src/compiler/constructs.nika crates/nikaia-std/src/compiler/lowered/constructs.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/project_check.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/project_check.nika crates/nikaia/src/main.rs crates/nikaia/src/project.rs crates/nikaia/src/parser/mod.rs tests/compiler/tests/check_constructs.nika tests/compiler/tests/check_constructs.stdout
Commit: nikaia check --constructs lists the syntax constructs a file uses, by line
Body: The walk is Nikaia (`compiler/constructs.nika`, `constructs_report`): every Item, Stmt, Expr and MatchPattern variant, one `Kind::Variant LINE` per use, sorted by line, walk order within a line. An expression's line is its span in `Parsed::expr_spans`, else the line of what holds it; a pattern has no span, so it takes its arm's guard or body line. For that, the grammar's `match_arm_body` now puts the span on a block body as `expr` does for the others (ADR-383 D4), else `else => {}` stood on the match's line. Rust for #557 / #125: the `--constructs` flag in `Cli`, `Explain::constructs` and its `explain_report` arm in project.rs (`constructs_report(&parsed.program, &parsed.expr_spans, &source)`), the one-rule grammar change in parser/mod.rs.
Fixes: #3666
Tests: check_constructs (new) green --both-settings, FAILED on $NIKAIA_OLD (`unexpected argument '--constructs'`); parser:: unit tests; clippy; pre-push incl. expectations
Gate: green
Deviation: the `else` pattern prints as `MatchPattern::Otherwise 5`, the variant's name in ast.nika, not `MatchPattern::Else 5` as *Done when* wrote it; the issue's own format is `Kind::Variant`
Found: none
Needs: none
Changelog: `nikaia check --constructs FILE` prints each syntax construct (Item, Stmt, Expr, MatchPattern variant) a file uses with its line, read by the parser, for the specification's coverage analysis.
Issue: wrong I5: *Done when* names `MatchPattern::Else`, but ast.nika's variant for `else` is `MatchPattern::Otherwise`; broke I4: it did not say that expressions and patterns carry no span of their own (patterns none at all, arm block bodies none in the table), which decides how a line is found
Comment: #3659 `nikaia check --constructs FILE` is built (#3666): one `Kind::Variant LINE` per use, sorted by line; the catch-all pattern prints as `MatchPattern::Otherwise`. #3659 can be set ready again.
Friction: none
Disk freed: none (cache 1.3G, disk 28G free, no new entry over 100 MB)
Reviewed: c8d46c0cac63de7a364cdef050c46e6060c19b590c81c6982792db33202cef26
Pushed: local d9d272ae97d7d01c7b0c9fbc540b956b95421f31
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
