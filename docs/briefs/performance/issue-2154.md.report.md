Result: partial
Files: scripts/drive.nika docs/supervisor.md tests/compiler/tests/drive_relower.nika tests/compiler/tests/drive_relower.stdout tests/compiler/tests/drive_merge_shared_checkout.nika tests/compiler/tests/drive_merge_shared_checkout.stdout
Commit: drive: time each merge-regeneration step, settle on a round that changed only LOWERED_DIGEST, reuse the settled binary for the ledgers
Body: drive_merge_regenerate prints a `MERGE timing` line (each build, lower-std, badges, ledgers, total). drive_lowered_print leaves out the `pub const LOWERED_DIGEST:` line, so a round that changed only the index digest counts as settled: that saves one build and one cold lower-std per merge, since the digest feeds compiler_identity and makes the cache cold. The ledgers step reuses the binary the settle built (drive_ledgers_refresh_on) and no longer runs another cargo build. #2078's order is unchanged. Tests: drive_relower gets the cases "index digest only" (settles in 2 rounds; HEAD's drive.nika escalates "lower-std did not settle after 5 rounds") and "merge build" (3 cargo runs, the ledgers step adds none). The timing figures are written as Ns in the test output.
Part: #2154
Tests: all 30 tests/compiler tests that use scripts/drive.nika pass; pre-push green; target/fast/nikaia check scripts/drive.nika clean; the "index digest only" case failed on HEAD's drive.nika (escalated after 5 rounds)
Gate: green
Deviation: item 2 (cut the conflicts in lowered.rs) not built: the driver settles a lowered-only conflict by taking their side and regenerating, the same as a clean merge, so the conflict adds no time. The time goes into the regeneration rounds. Per-file digests would need Rust changes in compiler_identity/commit.nika and would help only hand merges. A merge=union attribute would duplicate the LOWERED_DIGEST line and break the first build.
Deviation: item 3 (re-lower only what changed) built as fewer rounds and builds, not per-file reuse: compiler_identity (NIKAIA_COMPILER + LOWERED_DIGEST) changes with every merge, so reusing per-file lowering across identities is unsound without a decision on what the identity covers
Found: none
Needs: supervisor decision: whether lower-std may reuse per-file lowered output across compiler identities (needed for item 3 as written); the Done-when figure must be read from real merges' `MERGE timing` lines
Changelog: Driver merges: a `MERGE timing` line per merge; a round that changed only LOWERED_DIGEST counts as settled, which saves a build and a cold lower-std; the ledgers reuse the settled binary
Issue: meets I1-I13 except item 2, which presumes the conflict costs time; in the driver, the regeneration rounds do
Comment: #2154 Measure with the new `MERGE timing` line on the next real merges before building per-file re-lowering; the digest-insensitive settle and the ledger binary reuse should take about one build and one cold lower-std off each merge
Friction: none
Disk freed: 0 (target/nikaia-project-tests 2.0G, / 19G free)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: d018d9416d0c037ce1ef78a232cf68ab0d4e957057c7c3d99e0a71712f280b95
Pushed: local 3a93041a95e5c3484096516dd91572c32ae30a57
Supervisor: 2026-11-19: accepted; item 2 not needed (a lowered-only conflict costs no extra time), item 3's per-file reuse across compiler identities waits for the decision in #2227, measured first from the MERGE timing lines of real merges
