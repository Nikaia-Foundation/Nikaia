1. **Most time:** running the `drive_check` tests and doing the fails-before run in a `git archive` copy. The 100 s timeout killed that run once, so I repeated it. `fmt` also rewrote the whole test file, which I had to undo.
2. **Looked up:** `lower-std` writes into its sysroot (`--sysroot`, else `NIKAIA_SYSROOT`, else the build checkout), not into the cwd; and agent shells export `NIKAIA_SYSROOT=/home/user/Nikaia/crates`.
3. **Checks:** `drive_check_mark` (with and without the fix), 9 driver tests, the crate-ledger build with and without the variable, pre-push and warnings. Wasted: the timed-out run and the first test run on the `fmt`-rewritten file. `it` and `ledgers --check` were not rerun whole.
4. **One change:** `qa-task.md` or Core should say that a "package collision in the lockfile" between the checkout and a worktree means an inherited `NIKAIA_SYSROOT`; the comment in `drive.nika`'s ledger refresh already said so.
5. knowledge: Core | `lower-std` writes into the sysroot it resolves, not the directory it runs in, so run it in a worktree with `--sysroot crates`.
6. Fact: Core | Agent shells export `NIKAIA_SYSROOT` naming the main checkout, so a compiler run in a worktree or archive copy reads the checkout's `crates/` unless the variable is unset or set to that tree's.
6. Fact: Core | A "package collision in the lockfile" naming one crate under both the checkout and `target/check-tree` comes from that inherited variable.
6. Fact: Scripts | `nikaia fmt` on an old `tests/compiler/tests/drive_*.nika` rewrites the whole file, so don't run it on one for a small change.
7. Fact: none
