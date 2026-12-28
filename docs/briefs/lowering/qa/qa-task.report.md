Result: partial, the ledgers check and clippy are green on re-run, but `lowered_digest_names_its_set` stays red in this checkout until the uncommitted #5717 work is re-lowered
Tests: `nikaia run scripts/ledgers.nika -- --check`: every ledger current, exit 0; `cargo clippy --all-targets -- -D warnings`: finished, exit 0; HEAD's lowered digest recomputed from a `git archive` copy of `2f912384` with a Python script: matches the one `lowered.rs` names; the digest test itself was not re-run
Gate: red, `lowered_digest_names_its_set` (from the last short checks; its cause is uncommitted files, not an unpushed commit)
Deviation: none
Found: none
Needs: supervisor decision, how the uncommitted #5717 files get re-lowered or set aside before the driver's next short checks, since `drive.log` says "MERGE autostash conflicted in generated crates/nikaia-compiler/src/lowered.rs, took HEAD's copy, stash 69b4da057f keeps theirs"
Changelog: none
Issue: complete
Owner: none
Comment: #5717, your uncommitted lowered files are back in the tree but `lowered.rs` is HEAD's copy, so run `lower-std` again after the merge and do not copy the stashed `lowered.rs` over it
Friction: waiting on the re-runs, and one `sleep` call that the hook refused
Pushed: none

> No commit: I found no defect in the unpushed commits. The three red steps came from a full disk and from unfinished, uncommitted work in the shared checkout.
> 
> | Red step | Cause | Now |
> | :--- | :--- | :--- |
> | `ledgers.nika -- --check` | No space left on device. The log also shows compiler panics and failed directory creation in the same step. | Re-run: every ledger is current, exit 0. |
> | `cargo clippy --all-targets` | No space left on device while writing `nikaia-compiler`'s metadata. | Re-run with `-D warnings`: finished, exit 0. |
> | `lowered_digest_names_its_set` | The working tree's lowered files don't match its `lowered.rs`. | Still red in this checkout. The committed set at HEAD (`2f912384`) is consistent: I recomputed its digest from a `git archive` copy and it matches. |
> 
> Both re-runs used the working tree, including the uncommitted files.
> 
> **The digest test will stay red until someone deals with the #5717 work** (the builder on lists of views not ending at their last use):
> - **What is uncommitted:** changes to `check_core_stmt.nika`, `check_view_ends.nika`, their two lowered `.rs` files, `nikaia.proofs` and the known-defect test with its `.stdout`.
> - **How it got out of step:** `drive.log` shows that the driver's merge autostash conflicted in `lowered.rs`. It kept HEAD's copy, while the other changed files are back in the tree. The matching pre-merge copy is in the stash it names (`69b4da057f`).
> - **What fixes it:** the #5717 builder runs `lower-std` again, which rewrites `lowered.rs`. Copying the stashed `lowered.rs` back would be wrong, because it predates the merge. I did not touch any of these files.
> 
> **For the supervisor:**
> - **The driver's next short checks:** if they read this tree before #5717 has re-lowered, the digest step will be red again for the same reason.
> - **Disk:** `drive.log` shows only 630 MB free after the perf gate's cleanup. There are 23 GB free now, but the same run could fill the disk again. I did not find what freed the space or what used it.
