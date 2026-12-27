Result: done
Files: crates/nikaia-compiler/src/package_plan.nika crates/nikaia-compiler/src/lowered/package_plan.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: package_plan: find the derived preconditions largest file first, as the proofs
Body: bounds_package_plan sorts `finding` by `0 - sizes[at]` (the proofs' key); which files are in it is unchanged, and panics.rs keys every found result by file index, so only the start order moves. nikaia.proofs: 48 lines differ from HEAD's because HEAD's committed file is stale (HEAD's own binary lowering HEAD's copy writes the same); this change adds only 2 re-keyed trace lines.
Fixes: #4474
Pushed: local 79c56776f8cde4abd11747ae6dbbfba44db2a833
Tests: lower-std fixpoint (second build no-op, git diff unchanged); a cold lower-std of HEAD's copy (NIKAIA_OLD) and of the changed copy (new binary) write identical crates/ and packages/ trees apart from package_plan.{nika,rs}, lowered.rs digest and 2 trace lines in nikaia.proofs; a_package_of_three_files_is_proved_in_its_planned_order ok --both-settings; pre-push green (expectations 976, warnings none above census)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The bounds step finds derived preconditions largest file first: the logic package's cold `ledger panics` lap drops from 44.3 s to 35.4 s.
Issue: complete
Comment: none
Friction: NIKAIA_LOWER_TIMES=1 has no lap for the finding step alone, only `ledger panics` (finding + proofs), so the measurement quotes that whole lap
Disk freed: scratch HEAD copy removed; target/nikaia-project-tests 1.7G, / 11G free, no new entry over 100 MB
Fact: Ledger and bounds proofs | cold lower-std, NIKAIA_LOWER_TIMES=1, 4 cores, 2026-12-21: logic package `ledger panics` 44.264 s at 7918761d2 -> 35.404 s with finding sorted; compiler packages 56.7/57.0 s -> 55.6/55.9 s; whole lower-std real 4m54 -> 4m44 (one run each)
Reviewed: 82467cee2d65decf151664ea1f5dc5c0455639d1b555a9a2644b0ff06c1d3d29
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
