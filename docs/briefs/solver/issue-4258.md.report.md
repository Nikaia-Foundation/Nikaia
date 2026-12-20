Result: done
Pushed: local 4469be4e (commits d8ae7726 3703d040 e1da614d 2e8d3e43 0e673be4 4469be4e)
Tests: a_certificate_is_written_as_alethe passes (R, S, list read, quotient, least-i64 round trip; before the reader fix the quotient case and the least-i64 case printed `not read`); the_alethe_tool_exports_a_books_certificates ok in both settings; the_compiler_dumps_its_questions_as_smtlib ok; it -- solver_ prover_ logic_queries: 17 passed; clippy and fmt clean; lowered fixpoint holds; tools/alethe on the plain plus --bounds dump of packages/logic printed `exported 50609, valid 50609, invalid 0, not exported 0`
Gate: green
Deviation: the tool is run as `nikaia run --project tools/alethe -- DUMPDIR BOOK`, not as `tools/alethe.nika`, because it is a package that uses packages/logic
Deviation: files outside the brief's list: logic_smtlib.nika (list sorts and select, truncating quotient read, least-i64 read), proofs_answers.nika (dump key comment and QF_ALIA prefix), the lint fixes in sv_strategy.nika and sv_sampler.nika, and the two Rust tests of the removed lg_alethe_write in crates/nikaia/tests (deleted, now covered by the Nikaia test)
Deviation: the CI job builds packages/logic twice with NIKAIA_DUMP_QUERIES, plain and with --bounds, because the plain build reaches only 13,996 of the book's R/S keys
Found: 206 R and S keys of packages/logic/nikaia.proofs are not dumped by `nikaia build` or `nikaia build --bounds` with NIKAIA_DUMP_QUERIES (50,760 of 50,966 reached), so CI does not check them; cause unknown, suspected a third proving setting or a stale book entry; to settle, list the missing keys and run `where.nika` on their function
Found: NK1343 (internal compiler error) in packages/logic/tests/a_certificate_is_written_as_alethe.nika on `println(lg_smtlib_write(script.arena, ..., script.arena.boolean(false)))` inside a match arm that binds `script`; it should compile (a field read passed by reference); `let mut arena = script.arena.clone()` first compiles; cause unknown
Issue: wrong I7: the gap between the book and the dump comes from the proving setting (a plain build vs --bounds), not from proofs_ask_as; the issue's Carcara crate name `carcara-cli` is wrong, the crate is `carcara` (cargo install carcara --version 1.2.0 --locked)
Changelog: The proof books' R and S certificates are checked by Carcara: tools/alethe writes each R and S certificate of packages/logic's book as an Alethe proof (lg_alethe_of, step by step, no hole) and the CI job certificates checks all 50,609 with Carcara 1.2.0 on every push to develop
Friction: `nikaia fmt` on package files rewrites them to tabs, so it cannot be used on packages/logic; nikaia.lock files change with every build and have to be kept out of commits by hand
Disk freed: none; target/nikaia-project-tests 569M, / 37G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: accepted the deviations (tool run as a package with nikaia run --project, the files outside the list, two dump builds in CI); the Found lines are filed by the driver
