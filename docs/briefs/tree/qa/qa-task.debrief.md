1. **Time:** the one `nikaia check … --unproved-checks=error` of the compiler package (2.5 min). The rest was about ten short calls.
2. **Looked up:** how `unproved.nika` picks its file and counts refusals, the ledger `crates/nikaia-compiler/src/nikaia.unproved`, and the commit times of `0279b08f`, `74eeb9a2b7` and HEAD.
3. **Checks:** the package check was useful and settled the question. My first filtered listings (`grep -A3`, then `awk`) gave partial views of its output and were wasted; counting per error in Python should have come first.
4. **One change:** `qa-task.md` should say to run `git log <checked sha>..HEAD` first, to see whether a later unpushed commit already fixed the red step.
5. **The work order lacked:**
   - `rules-gap`: the input named `0279b08f` as red without saying that HEAD was already past it, with `74eeb9a2b7` fixing the step.
6. `Fact: Core | Before repairing a red step, run git log <checked sha>..HEAD, since a later unpushed commit may already fix it (74eeb9a2b7 did for 0279b08f, 2026-12-25).`
7. - `Fact: Ledger and bounds proofs | Unproved ratchet for one package: nikaia run scripts/unproved.nika -- --check --package crates/nikaia-compiler/src; the ledger is nikaia.unproved there, with per-file lines "file NAME index overflow division pub-field".`
   - `Fact: Ledger and bounds proofs | nikaia check assets.nika --unproved-checks=error in crates/nikaia-compiler/src took 2.5 min wall time and gave index 972, overflow 967, division 3, equal to the ledger (2026-12-25, 270e616993).`
