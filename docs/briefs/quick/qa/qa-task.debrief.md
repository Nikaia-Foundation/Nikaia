Result: done
Tests: `nikaia run scripts/unproved.nika -- --check` in `target/check-tree` at `4f880708`, with `target/bins/4f8807080e66/nikaia`, exited 0 with all three ledgers `current`; the rest of the suite and the ratchet test of `6b08f51e1a` were not run.
Gate: green
Deviation: nothing was committed, because the rerun passes and `6b08f51e1a`, which makes the driver rerun a killed check, is already in `b997947e17`.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the check log named the red step but gave no reason, so the cause had to be inferred from the kernel log, step durations and a rerun of the step.
Fact: Core | A mark check on a commit without `6b08f51e1a` can report a memory-killed `unproved` step as red, so check `dmesg` and rerun the step in `target/check-tree` before looking for a code defect (4f880708, 2026-12-27).
