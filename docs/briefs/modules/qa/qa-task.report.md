Result: done
Tests: `unproved.nika -- --check` reports all four packages current (compiler index 818); on the final code `two_directories` 3 and `director` 13 passed at both settings; `build_time` 17 and `comptime` 72 passed one edit earlier (before the warning tidy-up in `dependency_ledgers`); clippy, fmt and pre-push green, including 1470 expectation tests
Gate: green
Deviation: I amended my own local commit once to add the attribution lines, which `commit.nika` had not added from the subject I gave it
Found: pre-push prints, without turning a step red: "warning[NK1308]: `args` reaches `process::command` through the elements of it that start an argument, which the program may read as an option, through `pre_push_in_slot`, and it comes from outside the program." at scripts/pre-push.nika:671:9
Found: an untracked build folder is left in the checkout, shown by `git status --short` as "?? tests/compiler/directory_packages/values/target/"
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: finding which six sites were new took a second full check of an exported `origin/develop` tree, because `unproved.nika` names only per-file counts
Pushed: local 5c312a2bbaa0019560dd4a60bd012adb68a7c0a1
Commit: Guard the unit indexes the directory packages added, so the unproved ledger holds (#6136)
Files: crates/nikaia-compiler/src/build_eval.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/build_eval.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/nikaia.proofs

> The red `unproved` check is fixed and committed locally as `5c312a2b`, not pushed. The compiler package is back to 818 unproved index sites, its baseline (it was 824), and all four packages in the check report "current".
> 
> **Cause:** the directory-package work for #6136 added six index reads the prover can't prove:
> 
> - one in `bt_package` (`build_eval.nika`);
> - one in `dependency_ledgers` (`modules.nika`);
> - four in `modules_emit_reading` (`modules.nika`), because the loop's index now comes from `modules_emitted_order` instead of a range.
> 
> **Fix:** `.get(..)` with an early return in the first two places, and one bounds check at the top of the emit loop, which covers the other four. The `continue` in that check should never run, since the order only names real units. No baseline was raised.
> 
> **Checks:**
> 
> - The `build_time` (17) and `comptime` (72) test filters passed with the two new guards in the first two places and the loop check.
> - I then tidied one guard to remove two new warnings it had caused. After that, `two_directories` (3) and `director` (13) passed again, but I did not rerun the other two filters.
> - Clippy, fmt and pre-push are green, including the 1470 expectation tests and the warnings count.
> 
> **Left alone:**
> 
> - An untracked build folder, `tests/compiler/directory_packages/values/target/`, is in the checkout. I didn't create it on purpose and left it out of the commit.
> - Pre-push prints an `NK1308` warning for `scripts/pre-push.nika:671` (`args` reaching `process::command`). It doesn't turn any step red, and I didn't change that file.
