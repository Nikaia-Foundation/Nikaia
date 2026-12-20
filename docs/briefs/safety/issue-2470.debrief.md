1. **Most turns:** finding out what was still left to do. The issue's figures (313 warnings, `drive_read` with 66, the `mktemp` and `read_dir` sites) were older than the commits for #2577 and #2470, so I mapped all 48 `Root::Anywhere` sites to their functions before editing. Next came the one `drive_relower` failure. I traced it to an outward symlink and confirmed that with a probe.
2. **Looked up:** which functions are lane-directory helpers and which are leaf helpers. The issue names only a few, so I sorted the rest by hand. I also checked whether `Dir(".")` accepts absolute paths inside the checkout and outward symlinks (yes and no; probes, about 2 turns). The brief could have listed the remaining sites by function.
3. **Checks:** `nikaia check` before and after, the `drive*` tests, `focus_rotation`, `found_collected`, then `drive_relower` again, plus pre-push and the commit dry run. None was wasted. I ran no build or `lower-std`, since only scripts changed.
4. **Change that would have saved the most:** the driver should rerun the issue's measure command (`nikaia check scripts/drive.nika | grep -c NK1308`) and print the result in the brief when the issue already has commits that name it.
5. **What the issue lacked:**
   - `wrong I4`: the starting figures and *To build* steps 1–3 had been built before this run. I wrote "I4" in the report without checking `docs/issues.md`, so the rule number may be wrong.
   - `rules-gap`: no rule asks an issue to name the tests that set up paths `Dir(".")` will refuse, such as symlinks out of the checkout.
6. **Traps the next builder will meet:**
   - Fact: Core | `fs::Root::Dir(".")` throws "the name leaves the root" on a symlink that points outside the checkout, even for `fs::exists`. A test stub that links a compiler into `target/` must copy it instead.
   - Fact: Scripts | `fs::Root::Dir(".")` accepts absolute paths inside the working directory (`realpath` output) and `git rev-parse --git-dir` output (`.git`) in a main checkout.
7. **For the next builder in this area:**
   - Fact: Scripts | `target/fast/nikaia check scripts/drive.nika 2>&1 | grep -c NK1308` takes about 5 s. It gave 49 on 2026-11-22 at `bcff04c3`, all from the lane-directory helpers plus 2 `process::run` warnings at lines 447 and 462.
   - Fact: Scripts | `nikaia test --filter drive` in `tests/compiler` runs 29 tests in about 10 minutes, and `drive_relower` is the one that covers the ledger worktree.
