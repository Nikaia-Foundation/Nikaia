Result: blocked
Files: none
Commit: none
Body: Stopped before any reading or editing: the issue depends on #1912 and #1913, and `git log -400 --grep='Fixes #1912'` and `--grep='Fixes #1913'` find no fix for either. ADR-100 D7 (7937d12a, from #1984) decides the per-function entry (callees first, an SCC as one unit, keyed by text plus callee columns). It does not decide the on-disk form of the stored columns, which #1913 asks. Cache target/nikaia-project-tests 1.8G; disk 7.5G free of 252G; no cache entries created in this run.
Fixes: none
Pushed: none
Tests: none (nothing built)
Gate: green
Deviation: none
Found: none
Needs: #1912 (per-unit key of the unit's text plus the package declarations it reads, #1277 item 2), still open with no `Fixes #1912` in the last 400 commits; item 1 of #1308 waits for it
Needs: #1913 (on-disk form of the per-unit Checked and per-function ledger store that outlives one lower-std process), still open with no `Fixes #1913`; ADR-100 D7 settles only the per-function entry, not where or how the columns are stored
Changelog: none
Issue: broke I2: To build item 1 still names "the per-file key issue split from #1277, item 2" without its number (#1912), and items 2-3 do not say they wait for #1913, so the issue says no `Needs #N` itself; the dependency is only in the comments; broke I11: the Goal quotes 11.0 s for the ledger without a commit or a split by pass that matches the 2026-11-16 baseline (47.7 s, panics 28.6 s), and To build still does not name the panics pass, the largest cost
Owner: none
Comment: #1913 ADR-100 D7 (from #1984) decided the per-function contract entry; what is still open for #1308 is the on-disk form of the stored per-function columns and the per-unit Checked (file layout, key, where it lives under target/); once that is written down, #1913 can close
Friction: none
Disk freed: none (cache 1.8G, 7.5G free)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #1913
