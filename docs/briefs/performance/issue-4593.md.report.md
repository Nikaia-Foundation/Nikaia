Result: done
Files: scripts/perfgate.nika tests/compiler/tests/perfgate_baseline.nika docs/measuring.md
Commit: Perf gate: each row is counted with an empty user cache of its own, not the caller's
Body: Cause, reproduced on one binary (3098605994, callgrind-x86_64, 2026-12-22): a counted `check` used the caller's user cache. The run that adds a new `walks` entry may walk the whole cache (`cache_settle` in crates/nikaia/src/cache.nika, then `orchestrator::cache::prune` and `size_of`: when the size record is missing, the limit is passed, or every 32nd settle); the next run finds the entry and does not. On a copy of this cache without most of `proofs` (34,809 paths) that cost check.chain +34.8 M (505.7 to 540.5 M) and check.gate +34.5 M (1027.7 to 1062.2 M), a fixed amount as the issue describes. An empty XDG_CACHE_HOME showed nothing because it has nothing to walk. The settle itself is by design (#4298), so the gate changes: `{work}/cache`, emptied before each row, as `NIKAIA_CACHE_DIR`. No baseline or tolerance changed. Not proved: that this was the cause of the 02:53 run on 21809c23d, whose callgrind files are gone and whose commit is not in this clone; the driver runs `--digests` just before the gate, which normally adds the entry first, and why it did not help there is unknown. scripts/perfgate.nika also holds a line break `nikaia fmt` made in the head of `check_digests`.
Fixes: #4593
Tests: perfgate_baseline fails on the old gate (every row 1000 more) and passes on the new one; perfgate_trust passes. Real gate on a filled cache with NIKAIA_CACHE_LIMIT=1M, entry new then there: old check.gate +6.30 % (red) then +0.80 %, new -0.17 % both times. Done when: the driver's command in the driver's environment (copied from /proc, started by hand, not by the driver itself), two runs, 1027540165 and 1027530629 check.gate, 505035720 and 505038130 check.chain; by hand 1028344036 and 506021143: 0.08 % and 0.19 % apart. The driver's own 13:08 run and the old gate by hand were already within 0.05 %. pre-push green; no Rust and no compiler source changed, so no build, lower-std or clippy.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The performance gate counts each row with an empty user cache, so a count no longer depends on what the machine's cache holds
Issue: wrong I7: the "ruled out" run with an empty XDG_CACHE_HOME could not show the cost, which grows with the files in the cache; broke I5: the commit 21809c23d is not on develop and the driver's callgrind files were not kept
Comment: #4593 A cause of a fixed extra cost is reproduced: the first `check` that adds an entry to the user cache may walk the whole cache (`cache_settle`), the rerun by hand does not. On a cache of 34,809 paths it is +34.8 M in check.chain and +34.5 M in check.gate, on one binary (3098605994). The gate now gives each row an empty cache; the driver's command and a run by hand are 0.08 % and 0.19 % apart. The 21809c23d run itself could not be checked, its callgrind files are gone. If a gap returns, compare `target/perfgate/out/*.callgrind` of both runs for `cache_settle` first.
Friction: two perfgate runs at once share `target/perfgate`, and one summed the other's callgrind file (check.gate +99 %); my own detached run caused it, nothing in the gate refuses it.
Disk freed: 2.5 GB (my cache copy); target/nikaia-project-tests 5.8 GB, / 8.5 GB free, no new entry over 100 MB
Reviewed: 3ab16ddb23f42c95b7f92c3019ac1d69b9cfa302fa489398dda3bf2c73157bfc
Pushed: local 56dfcc220ebc7def96ae82177457675949c0d903
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
