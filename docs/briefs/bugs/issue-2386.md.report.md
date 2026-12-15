Result: done
Body: already fixed on develop by "A cache hit trusts its record: the rustc wrapper infers no ledger again" (Fixes #2395: project_lower_reading reads the files, asks host.cached() first, infers only on a miss; could_promise/lost-sync/keepers/exports are stored with the entry) and "A fresh project's lowering is recorded once nikaia.proofs is written, so its ledger is inferred once per build" (Fixes #2446); pinned by tests/compiler/tests/a_cached_crate_infers_no_ledger.nika and a_fresh_project_infers_its_ledger_once.nika; nothing committed
Pushed: none
Tests: cold `NIKAIA_CACHE_DIR=<fresh> NIKAIA_WRAPPER_TRACE=T nikaia build` of a git-archive copy of packages/logic/rod at 42d9dd4ff (target/fast/nikaia built from HEAD): exit 0 in 88 s, trace `logic ledger inferred`, `solver_rod ledger inferred`, `logic lowered`, `solver_rod_... lowered` (one inference per crate, the wrapper infers none); `nikaia test --filter a_cached_crate_infers_no_ledger` in tests/compiler ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Comment: #2386 Already fixed by "A cache hit trusts its record: the rustc wrapper infers no ledger again" (#2395) and "A fresh project's lowering is recorded once nikaia.proofs is written" (#2446). Cold build of packages/logic/rod at 42d9dd4ff traces `logic ledger inferred` once and the wrapper infers none; pinned by tests/compiler/tests/a_cached_crate_infers_no_ledger.nika. Can be closed.
Friction: none
Disk freed: target/issue-2386-cache (the cold build's cache) removed; target/nikaia-project-tests 1.9G, / 7.4G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-12: accepted (already fixed by #2395 and #2446, pinned by tests; close #2386 with the report's comment)
