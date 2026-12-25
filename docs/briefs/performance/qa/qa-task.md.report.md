Result: done
Files: packages/logic/nikaia.proofs
Commit: packages/logic: the proofs ledger a cold --locked build accepts
Body: the refresh in "ledgers: regenerate for the tree under test" wrote a nikaia.proofs that a cold --locked build refuses (one question at src/sv_cnf.nika:151 has no entry); a build from it writes this file, which passes --locked cold.
Pushed: local ab8c350d4aae0d093980cb9891308c7c7d86dd5d
Tests: bench_yaml_tsv passes (failed on HEAD, commit 1); packages/logic cold build --locked passes; unproved.nika --check --package crates/nikaia-compiler/src current (967/964/3); pre-push green
Gate: green
Deviation: the other ledger directories were not rebuilt (the red run showed them current)
Found: `nikaia run scripts/ledgers.nika -- --refresh` writes a ledger its own `--check` refuses: with packages/logic/nikaia.proofs as at `git show 3687c011e4~1:packages/logic/nikaia.proofs` a cold `NIKAIA_RUN_WALKS=1 nikaia build` (empty NIKAIA_CACHE_DIR, no target/) writes exactly the file of 3687c011e4, and on a `git archive 3687c011e4` copy `nikaia build --locked` then fails "1 question has no entry that checks. asked at src/sv_cnf.nika:151, in sv_cnf_fast_so_far"; expected: one build writes a file --locked accepts; cause suspected in trace adoption (crates/nikaia-compiler/src/proofs_answers.nika), settling check: diff the questions asked by the two builds; no decision needed
Needs: none
Changelog: none
Issue: complete
Friction: the unproved check of crates/nikaia-compiler/src exited -1 because the kernel OOM-killed nikaia (3.6 GB, dmesg) while clippy, perfgate and ledgers ran beside it; alone it passes (as 43b1d0f405 records); another session committed in this checkout during the run
Disk freed: 2.6G of scratch ledger copies; target/nikaia-project-tests 5.4G kept, 8G free
Reviewed: f66574072c68538d89c71e67a4c56d1f25c918a4fc648148b971b5dc179040c2
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
