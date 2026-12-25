1. **Most turns:** finding why the check tree kept a stale `nikaia-std` (`CARGO_LOG` gave nothing useful; `strings` on `dep-lib-nikaia_std` did). Next were the test fixture's missing `assets/badges` and the three over-census warnings.
2. **Looked up:** how `drive_check_suite` and `drive_merge_regenerate` use `LOWER`, `BUILD` and the target directories, and the fixture's stubs in `drive_check_mark.nika`.
3. **Checks:** `drive_` tests (51), the new case against the old `drive.nika`, warnings and pre-push. Wasted: two `CARGO_LOG` builds and a `nikaia fmt` I had to undo. I did not rebuild `457610ee` cold after the fix, so that rests on the reproduced cause.
4. **One change:** have `qa-input.txt` say where the check built (`target/check-tree`, its HEAD) and to reproduce there first; my build in the main checkout was green.
5. `rules-gap`: the input names no check worktree or target directory. `knowledge: Scripts | the check's worktree is target/check-tree with its own target/, and its ledger tree sits inside that target.`
6. `Fact: Core | Never point CARGO_TARGET_DIR of one worktree's build at another tree's target: Cargo keeps the other tree's units as fresh, and dep-lib-* under target/<profile>/build shows which sources they came from.`
6. `Fact: Scripts | A drive test whose merge regenerates needs assets/badges/ committed in its scratch repo, else it fails at "git add of the badges failed".`
6. `Fact: Scripts | nikaia fmt rewrites much of an existing drive_* test, so keep only your own lines.`
6. `Fact: Scripts | A commit touching scripts/drive.nika counts all its warnings, including ones already over the census at HEAD, so run scripts/warnings.nika on it early.`
7. `Fact: none`
