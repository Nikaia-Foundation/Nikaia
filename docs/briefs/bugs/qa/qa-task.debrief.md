1. **Cost:** most turns went into the regression test for the `drive.nika` fix (`const`, `"""`, `dir:`, `fs::temp_dir`, a multi-name `let`, a missing badges folder); most waiting was on builds and `lower-std`.
2. **Look-ups:** whose the uncommitted files were (driver log, `git stash list`), how the digest is computed, and the forms in `drive_relower.nika`.
3. **Checks:** comparing each commit's digest with the dirty tree settled the cause at once. The two `lower-std` runs gave no usable tree. Clippy and the later short-check steps were not run; I changed no Rust.
4. **One change:** `qa-input.txt` should list the checkout's uncommitted files, whose they are and which stash holds them.
5. **Lacked:**
   - `rules-gap`: nothing said the short checks read a dirty tree holding interrupted runs' work.
   - `rules-gap`: nothing said whether QA may reset generated files there; I did so under the rustc-error exception.
6. **Traps:**
   - `Fact: Shared checkout | A red lowered_digest_names_its_set with HEAD consistent means the dirty tree's lowered files and lowered.rs disagree; check the log for "autostash conflicted in generated".`
   - `Fact: Core | Nikaia has no triple-quoted string, multi-name let or fs::temp_dir: use push_str lines, fs::scratch() and .dir(path) on a command.`
   - `Fact: Probes | probe.nika --file takes only a relative path below the working directory, so copy a scratchpad probe under target/ first.`
   - `Fact: Scripts | A temp repo for drive.nika --merge-fetched needs assets/badges/ committed, or it escalates "git add of the badges failed".`
7. **Work area:**
   - `Fact: Scripts | drive_autostash_settle now restores a whole lowered set on a conflict in it; its test is drive_autostash_lowered_set (2026-12-27, 79f5203b).`
