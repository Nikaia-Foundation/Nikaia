Result: done
Files: crates/nikaia/src/sysroot.rs crates/nikaia/src/lib.rs crates/nikaia/src/parsed.nika crates/nikaia/src/lowered/parsed.rs crates/nikaia/src/lowered.rs
Commit: lower-std checks a package against std's library, its dependencies in own: a compiler method's lent parameter is lent from crates/nikaia
Body: Cause traced: sysroot.rs lower_package_in_book handed check_tools_file a library with the `crate =` dependency ledgers absorbed, where `compiler::Provenance` has copies = true (ledger_items.nika ledger_derives), so lends.nika lends_with's `!a_ledger_copies(ty, [world.library])` answered not lent; the compiler lowered its own `join` with its own types absent from its library, so `other: &Provenance`. A project's check reads std plus described only (project::foreign_library), its dependencies in own, and lends. The check and PackageFacts now read the library before the dependencies are absorbed; the inference still reads them. Pinned by a test block in crates/nikaia/src/parsed.nika (direct `a.join(b)` and the issue's fold), which lowers to `a.join(&b)` / `all.join(&one)` and compiles.
Fixes: #4564
Tests: cycle build + lower-std + rebuild + fixpoint green; lowered/parsed.rs now `a.join(&b)` and `all.join(&one)`; unfixed compiler (HEAD d4135004cf, uncached lower-std of a git archive copy, salt i4564a) lowered the same two shapes `a.join(b)` / `all.join(one)` (E0308); cargo fmt, clippy -D warnings green (clippy::type_complexity added to crates/nikaia lib.rs allow list for the lowered test runner, as the compiler crate allows it), sysroot:: unit tests 8 passed, pre-push green
Gate: green
Deviation: no tests/compiler/tests/known program: a test program is lowered by the project path, which lends correctly (a path dependency `lib::Pair` gave `all.join(&one)`, printed 3); only lower-std's `crate =` dependency path had the defect, so the regression test is a package test block in crates/nikaia/src/parsed.nika, committed with the fix
Found: none
Needs: none
Changelog: Fixed: a method of the compiler package called from crates/nikaia lends its parameter as the compiler lowered it (lower-std checks a package against std's library, its dependencies read from its own ledger, as a project does)
Issue: wrong I7: the Found's cause (lends_with answering false for a library method, by_value not in the ledger) was not it: the call is own (the dependency is absorbed into own) and sysroot_ledger_text keeps by_value; the copies of the dependency's type in the check's library turned it off
Friction: none
Disk freed: scratch git-archive copy removed; target/nikaia-project-tests 236K, / 49G free of 252G, no new cache entry over 100 MB
Reviewed: 1177b0d3ae79ca2bbdd17e3442f1a446f88e95db18a13bf28b230e53a83cf36e
Pushed: local 443145afd43a1b3f0b573cdcda3017e4924bc468
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
