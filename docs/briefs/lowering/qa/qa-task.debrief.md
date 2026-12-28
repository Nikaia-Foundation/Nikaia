Result: partial, the fix is committed in `target/check-tree` on branch `qa/lowering-bundle-gone` (f52e055587) and still needs `git cherry-pick f52e055587` on the lane's `develop`
Tests: the four red `solver_` tests passed on re-run before the fix, and all 11 `solver_` tests passed with it; the new `run_again_builds_again_where_its_bundle_is_gone` failed without the fix (exit 127) and passed with it; the three `run_again` tests passed with both settings; clippy finished without errors
Gate: green
Deviation: the edits, build and commit were made in the merge-check worktree `target/check-tree` instead of the lane's checkout, because my own `cd` moved the session there and I did not notice until after the commit; I also removed and rebuilt some entries in `~/.cache/nikaia` to try to reproduce the failure
Found: none
Needs: supervisor decision, will you cherry-pick f52e055587 onto the lane's `develop` before the driver's next check?
Changelog: `nikaia run` builds a program again when the `std` library it links has been removed, instead of failing every time with "error while loading shared libraries".
Issue: complete
Owner: none
Comment: #2421, the record of an unchanged run did not list the linked `std` bundle and its key holds only the plain bundle's stamp; f52e055587 adds the library to the record, and what removed it during the check is not known
Friction: finding why the library was missing, including a first probe and test program that linked the plain bundle and so could not show the defect
Fact: Core | A `cd` into `target/check-tree` can move the whole session into that worktree, so reach it with absolute paths or a subshell (2026-12-28, f52e055587).
Fact: Probes | A program links the counting run bundle only if `main` can start a child task or reads a `std::mem` count, so a probe of the bundle that `scripts/solver.nika` links can use `mem::allocations()` (2026-12-28, f52e055587).
