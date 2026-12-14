1. **Cost:** very little. The one real snag was that the checkout changed while I looked at it. My first `git status` showed `UU lowered.rs` and `.git/MERGE_HEAD`, and a few seconds later the merge was over. Nothing else took time.
2. **Looked up:** nothing from ADRs or the language. The brief said `qa-input.txt` was in `docs/briefs/solver/`, and I first tried `priority/`. The Core facts already warned about that path mix-up.
3. **Checks:** I ran `git status`, a grep for conflict markers, and `cargo build --profile fast -p nikaia`, which passed. None were wasted. I did not run the tests or `pre-push`, because I changed no files.
4. **Change:** QA runs on the driver's shared checkout, so a conflict-marker failure may already be repaired by the time QA starts. Add this to `qa.md` and the brief: "if the input shows only a merge-conflict build error, check `git status` and `.git/MERGE_HEAD` first. If the tree is clean and the build passes, report `Result: done` with no commit."
5. **Issue lacked:** `complete`. The input named the failing file, line and error. It did not say the driver's merge was still in progress when it was captured, which is the `knowledge:` item below.
   - `knowledge: Core | A QA input that shows diff markers in a file from "Merge branch develop" commits can describe a driver merge that has since completed. Re-check the tree before fixing anything.`
6. **Traps:**
   - `Fact: Core | `tests/compiler/tests/drive_pull.stdout` legitimately contains `<<<<<<<` text, so a grep for conflict markers over `tests/` is a false positive there.`
   - `Fact: Core | The brief's report path says `qa-task.md.report.md`, and `Files: none` / `Commit: none` is the report shape when nothing needs committing, but `commit.nika` is not run.`
7. **Topic section:** `Fact: none`
