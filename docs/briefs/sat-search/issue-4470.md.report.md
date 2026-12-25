Result: done
Files: packages/logic/src/sv_sat.nika packages/logic/nikaia.derived packages/logic/nikaia.lock docs/solver-research.md
Commit: logic: the SAT search keeps the square growth of its mode length, measured against constant, linear and kissat's
Body: Measured 2026-12-21, `compare --sat --timeout 60 --jobs 3 --files target/satcomp`, 128 files, eacf3a6f9's search, one variant changed in switch_mode: constant T 19 solved, 0 wrong, PAR-2 104.4 s; linear T*n 15, 0, 107.5 s; kissat 4.0.5 update_mode_limit (src/mode.c: stable gets the ticks the focused mode took, focused round n gets modeint*n*log10(n+9)^4 conflicts) 22, 0, 102.3 s; square T*n^2 (kept, unchanged code) 24, 0, 100.7 s. A second square run at 589436b81 gave 23, 0 wrong, PAR-2 101.3 s (25 at eacf3a6f9): run-to-run noise of one or two files. The code stays; the commit records the figures in switch_mode's doc comment and docs/solver-research.md.
Fixes: #4470
Tests: square re-run at 589436b81 ($NIKAIA_OLD, 39 min): 23 solved, 0 wrong, PAR-2 101.3 s; nikaia fmt --check sv_sat.nika clean; comment-only Nikaia change, no build needed
Gate: green
Deviation: Done when's 'at least 25 files' does not hold on this run's two measurements of the unchanged square (24 and 23, 25 at eacf3a6f9): it is wall-time noise of one or two files near the 60 s limit, not a change in code
Found: none
Needs: none
Changelog: none
Issue: broke I5: Done when fixes an exact solved count (25) from one wall-time run, but the same code gives 23 to 25 between runs; the criterion should be the property (the kept growth solves the most, 0 wrong)
Friction: run 1 timed out at 150 min running four 40-minute sweeps in one call; the measurements were reused from its scratchpad
Disk freed: none (cache 430M, root 49G free)
Reviewed: 9a7404780575adb66628929db65c69c540abb352b600ccb6102cf79dcb2188ee
Pushed: local b903dcdee1ec7c24907b8d925b2c52116ea23a05
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdMobXXsAux3BCrrzj
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
