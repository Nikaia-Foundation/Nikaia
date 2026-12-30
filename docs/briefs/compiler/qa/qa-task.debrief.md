Result: done
Tests: `target/fast/nikaia run scripts/workgate.nika -- --log` on `target/drive-work.log` (16:45) and on `target/work.log` (15:22) both ended `Work: green`; no compiler tests were run and no work log was rebuilt
Gate: green
Deviation: none; nothing was committed because `4af3a21a18`, already on `HEAD`, had raised the `sv_sat.nika` baseline line that the 10:42 check of `eddc38d76e` was red on
Found: at 16:54 the driver logged a red result of an older commit again, after `SUITE e5a57d35 short checks green, develop green at e7f87c97: pushed`; `docs/briefs/compiler/drive.log` shows `CHECK eddc38d7 red, no mark: nikaia run scripts/workgate.nika` (whether this is intended was not checked)
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: reading the oversized `qa-input.txt`, `check.log` and baseline diff output before comparing the check's commit and time with the baseline commit
Fact: Core | Before working a QA input, check that the red commit named in its first line contains the later fixes on `HEAD` (`git merge-base --is-ancestor FIX RED`), since on 2026-12-30 a 10:42 red of `eddc38d76e` was handed to QA after `4af3a21a18` had fixed it.
