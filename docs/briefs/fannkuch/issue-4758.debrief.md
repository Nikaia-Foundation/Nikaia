1. **Cost:** narrowing the `fast-unsafe.nika` NK1343 failure to a short probe took the most turns (about 4). The most waiting was four gate runs, the first 1m55s.
2. **Looked up:** which `benches/` files use `target::has`, how `game.nika` makes reverse-complement's input, and which gate rows CI and the driver count.
3. **Checks:** the `perfgate` test filter, the gate (first count, bless, 6f73ebfc0 reverted, restored), pre-push and `cargo fmt --check`. Close to wasted: the first count (the bless run counted the new rows again) and the 1m07s build of `fast.nika`. I did not run the new test against the old script, and the report doesn't say so.
4. **One change:** the brief tells builders to comment with `gh api`, `builder.md` says they have no GitHub access; keep only the `Comment:` field.
5. **Issue lacked:**
   - `rules-gap`: it did not say that no automatic run counts the `callgrind-x86_64` rows beyond `brc.nikaia`, `check.gate` and `check.chain`, so the new rows guard only hand runs. My report says `Issue: complete` and has this only under `Comment:`.
   - `knowledge: Measuring | target::has is used in three benches: fannkuch-redux, reverse-complement and brc/fast-unsafe.nika.`
6. **Traps:**
   - Fact: Measuring | To show a perf row goes red without a std fix, reverse the fix in a `git archive HEAD` copy and run the gate with `NIKAIA_SYSROOT=COPY/crates`; the shared checkout stays untouched.
   - Fact: Measuring | `perfgate.nika --only` still runs every build line, so even one row takes about 2 minutes warm (2026-12-23, 483b934d).
7. **Next builder:**
   - Fact: Measuring | Key files are `scripts/perfgate.nika`, `benches/perf.baseline` and `tests/compiler/tests/perfgate_*.nika`; measure with `PERFGATE_METHOD=callgrind target/fast/nikaia run scripts/perfgate.nika -- --only fannkuch-redux,reverse-complement-v3`.
   - Fact: Measuring | At x86-64-v3, fannkuch-redux (n 9) is recorded at 23,270,516 Ir and reverse-complement (fasta 250000) at 4,838,225; with 6f73ebfc0 reverted fannkuch-redux counts 28,539,038, +22.64 % (2026-12-23, 483b934d).
   - Fact: Measuring | The four fannkuch-redux-v3 counts of one source ranged from 23,251,227 to 23,279,161 Ir, about 0.12 % (2026-12-23, 483b934d).
   - Fact: Measuring | `benches/brc/fast.nika` builds again with a plain `nikaia build`, though `perf.baseline`'s comment says it does not (2026-12-23, e953a8d58).
