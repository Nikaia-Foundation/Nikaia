Result: done
Files: crates/nikaia/src/project.rs
Commit: A cache entry held until nikaia.proofs is written is not recorded when it holds a warning about a ledger the build has just changed
Body: the cache entry recorded after write_proofs (#2446) carried NK2403's warning, and the next build replayed it from the cache although the committed ledger now acknowledged the change; PendingRecord skips recording when its warnings are non-empty and nikaia.contracts changed since the lowering read it.
Pushed: local a5072e6b46289204d676eb12265645341940410a
Tests: it project::a_moved_cleanup_point_is_narrated_once passes (failed on HEAD); a_fresh_project_infers_its_ledger_once passes
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A warning that narrates a changed contract (NK2403) is said once again, not replayed from the cache on the build after.
Issue: complete
Reviewed: 6e1c6f384d1d69f6d26cd422356e82a2d46ec68ea5e94770ef752351febceb11
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
