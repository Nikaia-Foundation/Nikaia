1. **Most cost:** finding out whether the work had already landed. The patch path the issue names (`docs/briefs/performance/...`) doesn't exist, so I traced it through `git log` and winnow-grammar's cargo git db instead. That took about 4 turns.
2. **Looked up:** where winnow-grammar's history lives locally (`/root/.cargo/git/db/winnow-grammar-*`). I also had to find out whether the current pin `9562bd0` is on winnow-grammar's `main` and contains `cut_end_pop`. The brief could have given me the current pin and the state of the winnow-grammar PR.
3. **Checks:** `git log --grep` for #3344, `git log --first-parent` in the winnow-grammar db, `git show 9562bd0:src/rt.rs`, and the pin history of `Cargo.toml`. None was wasted. I ran no build or tests because nothing changed.
4. **One change:** before queuing an issue filed from a `Found:` that asks for an outside push, PR or pin, the driver should check whether the pin has moved since. This one was settled 8 days before the run.
5. **What the issue lacked:**
   - `broke I5`: it is a supervisor push-and-pin task filed with the defect template, so its probe, reproduce and test steps don't fit it.
   - `broke I9`: its main step (push to winnow-grammar, open a PR) needs GitHub, which a builder doesn't have.
   - `rules-gap`: no rule asks a `Found:`-derived issue to be checked against later commits before it is queued; the work landed as PR #69 the day after the decision comment.
   - `knowledge: Core | a winnow-grammar commit is on its main when "git log --first-parent <pin>" in /root/.cargo/git/db/winnow-grammar-* lists its merge.`
6. Facts:
   - `Fact: Core | Whether a winnow-grammar change is merged shows offline with "git log --first-parent <pin> | grep <merge>" in /root/.cargo/git/db/winnow-grammar-*, without GitHub.`
   - `Fact: Core | A patch path under docs/briefs/performance/ that an older Found names may be gone (the directory does not exist); look for the change in winnow-grammar's history instead.`
7. Work area:
   - `Fact: winnow-grammar | 2026-12-15: Nikaia pins winnow-grammar main 9562bd0 (PR #81); the #3344 cut_end change is PR #69 (51d2cc0, merged 2026-12-07), with cut_end_pop at src/rt.rs:1039.`
