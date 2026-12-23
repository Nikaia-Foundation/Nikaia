Result: partial
Fixes: none
Pushed: none
Tests: scripts/ledgers.nika -- --check red on b3b8faa88 (packages/logic and packages/logic/rod stale, every other directory current); --refresh rewrites no file; no tracked file changed by this run
Gate: red
Deviation: the check was run only on b3b8faa88's binary, not on origin/develop's; "develop's last successful CI run is 557afb217, so the unpushed batch brought it" is an inference
Found: `nikaia build` accepts and keeps a `nikaia.proofs` that `nikaia build --locked` refuses on the same sources, no decision needed (ADR-270 D22): at b3b8faa88, `cd packages/logic`, empty `NIKAIA_CACHE_DIR`, no `target/`: `nikaia build` leaves nikaia.proofs byte-identical, `nikaia build --locked` says "7 questions have no entry that checks" (src/sv_bv.nika:651 bv_operation, src/sv_check.nika:586 xor_gather, src/sv_check.nika:1162 sv_substitute_why); a book rebuilt from no file (14026 lines, committed one 82975) is refused too, 5 questions (src/sv_simplex.nika:704 new_var, :754 form_var); a warm-cache build drops 83 old `unknown` entries and then passes --locked warm, but that book fails cold with the same 7; suspected crates/nikaia-compiler/src/proofs_answers.nika (proofs_ask_as/proofs_ask_normal, cheap tier b11312ff5, or D5a b76857f2b); tried and not it alone: running the cheap tier before the `--locked` early return for an older solver's `unknown` (same 7 questions)
Needs: a solver/prover builder for the Found above; the batch stays red until then (regenerating the ledgers does not fix it)
Changelog: none
Issue: complete
Friction: scripts/ledgers.nika --check prints the first 40 lines of a failed --locked build (ledgers_check, `ledgers_head(out, 40)`), which for packages/logic are all NK1261 warnings, so suite.log never shows the `--locked` error; one logic build takes 4 minutes and a from-scratch one 14
Disk freed: nothing needed; target/nikaia-project-tests 2.0G, 44G free; no new large cache entry kept
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
