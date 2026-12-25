Result: done
Files: crates/nikaia-compiler/src/proofs_answers.nika crates/nikaia-compiler/src/lowered/proofs_answers.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia/src/project.rs crates/nikaia/src/proofs.rs packages/logic/nikaia.proofs tests/compiler/tests/a_consumer_build_keeps_its_dependency_book.nika tests/compiler/tests/a_consumer_build_keeps_its_dependency_book.stdout
Commit: A consumer's build keeps its dependency's nikaia.proofs (ADR-270 D23)
Body: A member lowered as a dependency (unproved-checks allow) asks a subset of its own build's questions and rewrote its nikaia.proofs pruned to it (rod's build dropped 2073 lines of logic's book, among them the rule `length|level_rows|level_vars` of SvSimplex, so sv_simplex.nika:2588 lost proven::read). Now such a member's book is read with `held` (proofs_book_read_held) and render keeps every entry, invariant and trace it held besides the asked ones; logic's book regenerated with --search-unproved (rule back, a plain logic build and a rod build leave it byte-identical). Rust added for #557/#125: Book::read_held (hand-through) and the AS_DEPENDENCY flag in project.rs.
Fixes: #4231
Tests: new a_consumer_build_keeps_its_dependency_book failed on the unfixed compiler (book "no", --locked 1), passes with the fix (--both-settings); cold lower-std (empty NIKAIA_CACHE_DIR, 0 of 286 from cache) leaves lowered/logic byte-identical to HEAD; logic build then rod build leave packages/logic/nikaia.proofs byte-identical; clippy clean, proofs:: 5 and project:: 10 unit tests pass, pre-push green
Gate: green
Disk freed: packages/logic/rod/target and the scratch cold cache deleted; target/nikaia-project-tests 843M, / 34G free of 252G, no new cache entry over 100 MB
Deviation: Done-when checked as a cold lower-std in the checkout with an empty cache dir, not on a git-archive copy with --sysroot.
Found: A warm lower-std keeps a stale per-file lowering after a rules invariant's parts change: proofs_keep_recorded (proofs_answers.nika:1583) checks a `u PLACE` line only by proofs_book_holds_invariant (contains_key), so after packages/logic/nikaia.proofs got `src/sv_simplex.nika:SvSimplex/rules/proven/...` back with `length|level_rows|level_vars`, `target/fast/nikaia lower-std` kept `*(&self.level_vars[nikaia_std::index::at(level)])` in lowered/logic/lowered/sv_simplex.rs while a cold one (empty NIKAIA_CACHE_DIR) wrote the proven read; should match the cold run (cache must not change output); traced: the `u` record holds no digest of the invariant's parts.
Needs: none
Changelog: A package's nikaia.proofs is no longer pruned when a program that depends on it builds; it keeps the entries its own build asked (ADR-270 D23).
Issue: wrong I7: the book answers do not split run to run; logic's book lost the rule because a consumer's build (rod, logic lowered at allow) rewrote it pruned to its own questions, and driver run 516d17e94 committed that book.
Friction: none
Reviewed: c6f83332e1e397f8669a04f58e0ec60ff7a3a61f11a304ebffb99293bea3b068
Pushed: local ce1a05732f79d74666950feaddcd0cc8ab74a4af
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
