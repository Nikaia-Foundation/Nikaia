Result: done
Files: crates/nikaia/src/bounds.rs
Commit: bounds: a proof's question no longer hashes the ledgers it does not hold
Body: `question_of` built all of `asked_of` and used only the facts hash of it; the ledgers it read are in `ledger_reads`. Since 2861f2727b the unproved-checks report asks a question per file in every check, so `check.project.all` went 3215 M to 3558 M instructions (baseline 3439 M); now 3185 M, same output. Existing Rust, no decision moved.
Pushed: local 941e70155f91e6261b7f8b6f045604dddd03ec5c
Gate: green
Reviewed: 3679a6b6e39e95be6b26aaf1e41e82f0b7de7b79772dd24e65b9f54ac8c3513f
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuncSFJP7sWdeUEALv
