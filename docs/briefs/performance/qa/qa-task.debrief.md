**(1) Cost.** Waiting on builds and tests: the unproved check (2m10s), the `drive_` tests (2m14s) and repeated `drive_merge_check` runs. In turns: running `nikaia fmt` on `drive.nika`, which rewrote 2,500 lines and had to be undone.

**(2) Lookups.** How `unproved.nika` words a killed child, and that `drive.nika` matched only cargo's `signal: 9, SIGKILL`. Also that `examples/http` had moved to `packages/http`.

**(3) Checks.** Used: `unproved.nika --check` alone, the `examples::no_example` test, `drive_merge_check` with and without the fix, `--filter drive_` (54 passed) and pre-push. None was clearly wasted, though `--filter drive_` found nothing beyond the one test I changed.

**(4) One change.** The fmt warning in Core covers only compiler `.nika` files. It should also say not to `nikaia fmt` `scripts/drive.nika`, which is not in fmt form at HEAD.

**(5) What the brief or input lacked.**
- `rules-gap`: the QA input gave no exit detail or kernel-log line for the failed unproved step, and it stopped at `exit -1:`.
- `knowledge: Scripts | A script's child killed by a signal shows only as exit -1, so the driver's SIGKILL rerun has to match the script's own wording.`

**(6) Traps.**
- Fact: Scripts | `scripts/drive.nika` is not in `nikaia fmt` form at HEAD (formatting it gave a diff of about 2,500 lines, 2026-12-26), so edit it by hand and do not format it.
- Fact: Core | A directory moved by a commit can leave an untracked `target/` behind (`examples/http` after #4656), which turns `examples::no_example_is_neither_run_nor_declared` red until it is removed.
- Fact: CI and caches | When a driver step dies with `exit -1`, check `dmesg` for a memory-cgroup kill before looking for a code cause.

**(7) Work area.**
- Fact: CI and caches | `nikaia run scripts/unproved.nika -- --check` run alone takes 2m10s wall and 6m user (2026-12-26, e76b2532); the compiler package reads index 964, overflow 958, division 3.
- Fact: CI and caches | The driver reruns a killed short check alone in `drive_beside_judged` (`scripts/drive.nika`), tested by `tests/compiler/tests/drive_merge_check.nika` (about 34 s, 2026-12-26, e76b2532).
