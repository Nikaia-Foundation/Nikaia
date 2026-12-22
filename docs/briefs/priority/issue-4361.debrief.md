1. **What cost the most turns and time:** measuring what each kind of count costs.
   - `nikaia check` of one compiler file ran past 12 CPU-minutes and reported the whole package. I had to switch that tree to `lower-std --findings`, which takes 4 minutes.
   - The one-time `--all --write` census took 20 minutes.
   - A NK1343 rustc mismatch (EitherText pushed into a Vec<Text>) cost several more turns to narrow down to a probe.
2. **What the brief could have handed me:**
   - That `lower-std --findings` exists, and what its output looks like.
   - That checking one file in a package reports the whole package.
   - The pinned-program rule in `project_tests_pinned` (`.stderr` or `.stops`).
   - How pre-push's index-copy slot runs a script through `env::current_exe()`.
   - Where `drive_launch` picks its kinds.
3. **Checks run:**
   - The `pre_push_*`, `drive_scripts_only` and new census tests: 7 passed.
   - A real pre-push with my files staged: green.
   - `nikaia check` of each changed script, to confirm the warning counts did not move.
   - Wasted: the first attempt to check one compiler file with `nikaia check`, which I killed after 12 minutes.
4. **One change that would have saved the most:** a Core line giving the cost of each counting path and the command to use for each tree.
5. **What the issue lacked:**
   - `rules-gap`: the issue does not say which trees count, or how long a short check may take.
   - `knowledge: Core | nikaia check of one package file reports, and pays for, the whole package; for crates/nikaia-compiler use lower-std --findings.`
   - `knowledge: CI and caches | nikaia check cannot read crates/nikaia/src, because its path dependency resolves to nikaia-compiler/src/src.`
6. **Traps for the next builder:**
   - `Fact: Lowering | A fn returning `x.strip_prefix(..) ?? x` that is called once with an owned argument returns EitherText; pushing its result into a Vec[String] passes the checker but rustc refuses it (NK1343).`
   - `Fact: Core | A new Nikaia warning in a staged .nika file is red in pre-push and the driver's short checks; fix it, and lower docs/warnings.baseline with `scripts/warnings.nika -- --update PATHS`.`
7. **For the next builder in this area:**
   - `Fact: CI and caches | lower-std --sysroot crates --findings re-checks crates/nikaia-compiler/src (286 files) in 4m04s and finds 5,086 warnings (2026-12-20, 25a04a8b1).`
   - `Fact: CI and caches | scripts/warnings.nika --all takes 20m18s and counts 6,423 warnings in 3,646 files; the census is docs/warnings.baseline (2026-12-20, 5bb22f30).`
   - `Fact: CI and caches | nikaia check of all scripts/*.nika and tools/*.nika together takes 31 s; one test program takes about 0.25 s (2026-12-20, 25a04a8b1).`
