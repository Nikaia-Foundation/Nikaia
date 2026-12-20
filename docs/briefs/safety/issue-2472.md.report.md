Result: done
Files: scripts/ledgers.nika
Commit: ledgers.nika: its paths pass the raw path sink check by proof (ADR-raw-sinks-1 D11, D12)
Body: The copy of the ledger directories is a `fs::scratch()` root instead of `mktemp -d` output; the built ledgers and kept locks are looked up under that root, the checkout's under `fs::Root::Dir(".")`. Earlier commits of this issue: batch.nika, cycle.nika (DIR guarded by `path::is_below`, files under `Dir(".")`, their tests run in the scratch directory with DIR `.`), commit.nika (report and listed files under `Dir(".")`, `fs::scratch()` for the digest copy and the private index). Literal toolchain and template paths stay under Anywhere: a symlinked target/ leaves `Dir(".")` at run time.
Fixes: #2472
Pushed: local 6a88e31b2a7281335ed17a28239e896b6bcba857
Tests: nikaia check of batch, cycle, commit, ledgers: no NK1308; no trusted:, [allow] or mktemp in them; tests/compiler programs batch_lines batch_auto_accept batch_frontmatter batch_supervisor found_collected release_released_list, the 11 commit_*, ledgers_lists_and_checks drive_ledgers_tree drive_relower drive_scripts_only all ok; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: scripts/batch.nika, cycle.nika, commit.nika and ledgers.nika pass the raw path sink check by proof: batch and cycle take DIR only as a relative path below the working directory, all four open their files under `fs::Root::Dir(".")` or a `fs::scratch()` root, and no `mktemp` is left.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.3G, / 17G free, no new cache entry over 100 MB)
Reviewed: 8ee2e629eaeaf7dcf42fdb49b7eecd9faad33249dd7c4764f982eeb5d9ad4ebb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
