1. **Cost:** getting the repair's `cargo clean` right took the most, going by my notes since I didn't count turns. An unknown package name fails the whole clean, and `--target-dir` needs a `CACHEDIR.TAG`. After that came six new warnings in my first draft, and a `cd` into `target/check-tree` that bound the session to the driver's live worktree.
2. **Looked up:** how cargo records sources below the target directory, what `cargo clean --workspace -p` reaches, which operands `process::is_operand` refuses, and the warning counts `scripts/drive.nika` already has (NK1308 10, NK1350 5).
3. **Checks:** `nikaia check`, `fmt --check` on the new test, two `nikaia test` runs (5, then 9 passed), and a scratch cargo workspace that reproduced the bug.
   - Wasted: the first test run, because I edited the script while it ran, and a `cargo clean --dry-run` in the check tree, which waited on the live check's lock until I killed it.
   - Not run: `pre-push.nika`, `scripts/warnings.nika`, a real check that merges `develop` followed by a second one, and the new test against the old behaviour. The report's `Result: done` therefore rests on the scratch workspace for that half of *Done when*.
4. **One change:** builder.md should say "never `cd` into or run cargo in `target/check-tree`; reproduce cargo behaviour in a scratch workspace". Because of that `cd`, I also skipped `pre-push.nika` and `commit.nika`.
5. **Issue lacked:**
   - `rules-gap`: half of *Done when* needs a restarted driver and two real checks, which the builder may not cause; the issue should name a stand-in check or give that step to the supervisor.
   - `rules-gap`: the probe found 0 mixed lists, so the broken state was already gone; the issue should give a recipe that recreates it.
   - `knowledge: Core | cargo clean -p X fails whole (exit 101) when one package name is unknown, so names read from build files need a fallback.`
6. **Traps:**
   - `Fact: Core | Never cd into target/check-tree: it is the driver's worktree, a check may be running there, and the session can become bound to it; use git -C and absolute paths.`
   - `Fact: Core | commit.nika and pre-push.nika work on the current directory and I found no option for another, so run them from the main checkout.`
7. **Work area:**
   - `Fact: CI and caches | Cargo writes sources below the target directory relative to it, so two trees sharing one target directory can take each other's library as fresh; the merge tree now builds in target/ledger-target (2026-12-25, 6571077e).`
   - `Fact: CI and caches | nikaia run scripts/drive.nika -- --check-target DIR shows the check's target directories and any mixed-up packages; its test is tests/compiler/tests/drive_check_target.nika (2026-12-25, 6571077e).`
