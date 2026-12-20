1. **Most time:** the background test run of the 37 `drive.nika` test programs, which was one wait of several minutes. After that came deciding which hooks to guard: that meant checking whether each test passes a relative lane or an absolute temp path.
2. **Looked up:** ADR-108 D3, to confirm that a `Dir(".")` root accepts an absolute name inside the working directory. Also the `path::is_below` signature (one argument, and it refuses absolute paths), and `agent.nika`'s guard style. The brief could have named `drive_here()` from the fix for #2470 and said that `std::path` needs its own `use` line.
3. **Checks run:** `nikaia check` three times (needed), the 37 drive tests (needed), and `pre-push` (needed). The large `syntax.nika -- is_below` output was wasted: a grep of `paths.nika` answered the question.
4. **One change:** the issue should give the current NK1308 count and its groups, the output of a `check | grep NK1308 | sort | uniq -c` run on HEAD at filing time. Then the plan, "replace the root, then guard", is visible at once.
5. **What the issue lacked:**
   - `wrong I5`: it gave about 110 NK1308 left after the fix for #2470; HEAD had 49.
   - `rules-gap`: it did not name the two `process::run` program warnings (the `realpath`-derived child compiler), which a path guard cannot clear.
   - `knowledge: Scripts | Under Dir(".") a path from outside needs no guard to clear NK1308; the root's run-time check proves it (ADR-raw-sinks-1 D11), so a guard only adds a clean refusal message.`
6. Traps for the next builder:
   - `Fact: Scripts | A program path from realpath or other process output draws NK1308 at process::run; build it from a literal-returning fn (drive_tree_target()/fast/nikaia) instead.`
   - `Fact: Scripts | path::is_below in a script needs its own use std::path line; drive.nika imports std modules one per line.`
7. Topic facts:
   - `Fact: Safety (raw sinks) | scripts/drive.nika: 0 NK1308 at commit 849192cb (2026-11-22), measured by target/fast/nikaia check scripts/drive.nika | grep -c NK1308; it was 49 at 5d23819ad.`
   - `Fact: Safety (raw sinks) | Its tests: the 37 tests/compiler programs that grep -l drive.nika finds, run in one nikaia test --project tests/compiler with one --filter per name; all 37 passed on 2026-11-22 at 849192cb.`
