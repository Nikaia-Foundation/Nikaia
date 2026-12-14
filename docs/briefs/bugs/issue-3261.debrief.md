1. **What cost the most:** the second cause. After the first build cycle (about 10 minutes, since a `bounds_*.nika` change re-proves std), `xs[p]` was still checked. A temporary trace was needed to find that `follows_only`'s rebinds check counts the counter's own `t += 1` as rebinding it. Next most: a plain `check --bounds` on `logic` disagreed with `--bounds-trace`, until I found that a plain check only reads the package's `nikaia.proofs`.
2. **What I looked up that the brief could have given me:** that `--bless` does not write a test's `.bounds` file, and its format (the file's own section of `check --bounds`, header without the "- written without their check" suffix). Also that `--bounds-trace` needs `--bounds` alongside it, and that `bounding_followers` / `follows_only` live in `bounds_walk.nika` / `bounds_body.nika`.
3. **Checks run:**
   - Run: 2 build cycles plus a fixpoint build, the probe matrix of 7 shapes, the new test on the new and old binaries, clippy, `cargo fmt`, pre-push.
   - Wasted: the first `--bounds-trace` without `--bounds` (it printed only warnings), and three hand-made `logic` probes. They proved fine because the gap was the proofs file, not the walk.
4. **Change that would have saved the most:** builder.md should say that a package's plain `check --bounds` serves stored answers from its `nikaia.proofs`, so a fix shows there only after `--bounds-trace` or once the file is regenerated.
5. **What the issue lacked:**
   - `wrong I7`: the traced cause (`bounding_followers` is called only from `bounding_for`) was half of it; `follows_only`'s `rebinds` also refuses the counter's own step.
   - `knowledge: Ledger and bounds proofs | a test's .bounds file is written by hand from check --bounds; --bless does not create it.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | check --bounds on a package reads its committed nikaia.proofs, so a walk fix shows there only under --bounds-trace (which searches) until that file is regenerated.`
   - `Fact: Ledger and bounds proofs | follows_only (bounds_body.nika) counts any Stmt::Assign to the counter as a rebinding, so a while counter's own t += 1 fails it; use follows_only_counter.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | while followers: bounding_while_followers and bounding_counter_end in bounds_walk.nika, follows_only_counter in bounds_body.nika (2026-12-06, 6d8ce303).`
   - `Fact: Ledger and bounds proofs | a cycle after a bounds_*.nika change took about 10 minutes per lower-std, and target/nikaia-project-tests stood at 1.9G (2026-12-06, 6d8ce303).`
