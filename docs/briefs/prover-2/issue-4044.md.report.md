Result: done (item 5 finished by the supervisor in 3a9bec3dc8)
Files: docs/builder-facts-lookup.md
Commit: Bounds measure: check --bounds scripts/drive.nika counted before and after #4044's walk changes
Part: #4044
Body: `check --bounds scripts/drive.nika` fell from 37,752,520,392 Ir (a62cc7f334, parent of b76857f2b) to 33,333,261,061 Ir (702aaa236e), -11.7 %. 976 commits lie between, with other walk changes, and each binary ran on its own commit's tree (drive.nika grew), so this is the difference of the two commits, not the issue's effect alone. Verdicts: indexes 358 of 433 proved before, 391 of 472 after; operations 59 of 152 before, 63 of 165 after. No walk only the lowering needs shows in this measure, in either binary: `proven_for_lowering` runs once inside `panics::infer` (16.15 G before, 7.37 G after) and `proven_taken` hands its proof on (0.01 G); the other callers of `proven_run` belong to the report (`unproved` 2.07 G before, 2.19 G after). Whether that holds for packages/logic, where the 52 G was recorded, is not counted yet. simplex so far only natively, cold: 107 s wall (312.6 s user) before, 134 s (421.0 s user) after; 44 files with 2212 proved and 2093 checked before, 51 files with 2909 and 2722 after. It rose in time, with a larger input.
Tests: none run (documentation only); pre-push green on the staged file
Gate: green
Deviation: the issue's second command, simplex, has no callgrind figure; the table of 087fddda1 (203.48 G) stays in the document for it
Found: none
Needs: a later run to collect the simplex counts. Two detached callgrind runs go on after this run (valgrind pids 27160 before, 27161 after, about 2 of the 4 cores; my estimate from their rate is 2 to 5 hours from 21:16 UTC). Each appends `<label> exit N` to /tmp/claude-0/issue-4044/cg.log and writes /tmp/claude-0/issue-4044/before_simplex.cg or after_simplex.cg; then `bash /tmp/claude-0/issue-4044/ann.sh before_simplex after_simplex` gives the layers. The after run reads its sysroot from the shared /home/user/Nikaia/crates, so a change of std there during the run could disturb it: compare its verdicts with 2909 proved / 2722 checked. Kept for the before run: the worktree /home/user/nk-before (2.3 G), to be removed afterwards with `git worktree remove --force /home/user/nk-before`, and /tmp/claude-0/issue-4044 (0.7 G). To free the cores instead, end the two pids; the counts then start again from zero.
Changelog: none (measurement only)
Issue: the simplex measure no longer fits one run: packages/logic takes 134 s natively on 4 cores (35 s on 087fddda1), and callgrind runs its threads one after another
Owner: none
Friction: MY MISTAKE, needs the supervisor's eye: my measuring script ran `rm -rf target` in the shared checkout /home/user/Nikaia and deleted its whole `target/`. Known lost: target/fast, target/bins (702aaa236ed5, 318563fd00f3, 3e8fea05e900, 4a6e3597c452, d2350fd4b3ca), the driver's worktree target/ledger-tree (detached at 37b1678e42; I had not looked whether it held uncommitted edits, so such edits would be gone); possibly also the nikaia-project-tests cache, ledger-target and driver logs or stamps, which I had not listed. Rebuilt: target/fast/nikaia and target/bins/702aaa236ed5/nikaia (same sha256 as before). Not restored: everything else; `git worktree list` shows ledger-tree as prunable, and drive.nika re-creates it. No tracked file was touched. The script now refuses any directory outside its scratch copy.
Disk freed: none on purpose; target/nikaia-project-tests is absent (see the deletion named under Friction), 37 G free on /; no new cache entry over 100 MB
Reviewed: b0cc5ceca32bf7c20ba8902ea608e89d0204b35f1911ccf95672b2c5ae543c84
Pushed: local 9938c6a74781529e694fd70460bbe9eb58f3bc8a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
Supervisor: 2026-12-23: accepted; the drive figures stand. The simplex counts are collected by the main session from the two callgrind runs, which then finishes the issue. The deleted target/ held only rebuildable files.
