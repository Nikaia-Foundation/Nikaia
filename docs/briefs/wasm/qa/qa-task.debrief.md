1. **Most time:** the `lower-std`/build cycle, about 30 minutes in three background waits. The full-tree `warnings.nika --all` run also cost a 10-minute foreground call that I then did not use. I made it before I knew `warnings.nika -- FILE` counts the whole compiler tree.
2. **Looked up:**
   - How `warnings.nika` counts a tree: a file under `crates/nikaia-compiler/src/` is counted with the whole package.
   - That `nikaia fix` applies the NK1261 and NK1350 edits.
   - That `--report` only accepts a relative path.
   - `qa-input.txt` is capped at about 100 lines, so it showed 2 of the 11 over-census files.
3. **Checks:**
   - Ran: `warnings.nika` on the tree (twice), the `lower-std`/build fixpoint, `--update` for the census, and `tests/compiler --filter wasm` (20 ok).
   - Wasted: `--all` (10 minutes, unused), and an earlier `warnings.nika` run with no paths ("0 in 0 files"), which told me nothing.
   - Not run: `pre-push.nika`, clippy (no Rust changed), and `nikaia fmt --check` verdicts on three files. `fmt --check` named `check_extern`, `emit_core_calls` and `render`. I did not check whether HEAD was already unformatted there.
4. **Brief change:** tell the QA agent that `qa-input.txt` truncates the warning list. The brief should say to run `nikaia run scripts/warnings.nika -- <any compiler .nika>` once and read its group headers. It should also say that `nikaia fix FILES`, then the cycle, then `--update` is the fix for NK1261/NK1350.
5. **Issue lacked:** `rules-gap`. No rule asks the driver to put all the group headers into `qa-input.txt`. `knowledge: Scripts | warnings.nika counts the whole compiler package for any file in it, so a QA input that names 2 files may hide more.`
6. **Traps:**
   - `Fact: Scripts | qa-input.txt's warnings section is capped (~100 lines, first sites only); rerun warnings.nika on one compiler file to get every "N, the census says M" header.`
   - `Fact: Scripts | files added before 5bb22f309 have no census line (0), so every warning in them is red; intersect the site lines with 'git diff -U0 origin/develop HEAD' to separate new sites from old ones.`
   - `Fact: Scripts | nikaia fix on a whole file also clears old warnings, so run warnings.nika -- --update after it or the census stays higher than the count.`
7. **Next builder, same area:**
   - `Fact: Warnings census | warnings.nika on one compiler file takes about 4 minutes and counts all 288 files; it ended at 4871 warnings, green, 2026-12-21, commit 705bed6f.`
   - `Fact: Warnings census | the fix cycle (fix, lower-std, build, lower-std) reached a fixpoint after 2 builds, with no lowered diff on the second.`
