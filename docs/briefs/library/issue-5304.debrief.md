1. **Cost:** The two background cycles took the most time: build, fixpoint and known defects, then clippy, tests and pre-push. The most turns went on finding out why the probe already passed: comparing older binaries, then checking which commits the filing run's history held.
2. **Looked up:** The commit that fixed the probe (ed9f95fbdd, for #5012), ADR-type-kinds-v1 D9, ADR-specialization-1 D9, and where findings get their final form (`check_walked_settle`).
3. **Checks:** I ran `lower-std` with its fixpoint, the known defects, 155 program tests at both settings, 223 `it` tests, clippy, fmt, warnings and pre-push. Clippy ran twice because my first filter cut its output before the result. The 223 `it` tests probably added little beyond the program tests.
4. **One change:** The driver should run a Found's probe on the lane's HEAD before queuing the issue, and put the output in the brief.
5. **Issue:**
   - `wrong I7`: it says the brackets are read as an index, but on HEAD the probe passes with NK1233 and prints 1.
   - `rules-gap`: the issue did not name the commit its probe ran on, which would have shown that ed9f95fbdd was missing there.
   - `knowledge: Lowering and lower-std | A call of another package's function that walks a type is rewritten to its copy's name, lib__walked, before the check, so the checker sees that name.`
6. **Traps:**
   - Fact: Probes | When a filed probe passes on HEAD, `git merge-base --is-ancestor FIX FILING_RUN_COMMIT` shows whether the filing run simply lacked the fix.
   - Fact: Core | Judge clippy by its exit code, not by `head` of its output, since the grammar's "Unused rule" warnings fill the first lines and do not fail it.
7. **Same area:**
   - Fact: Package copies of walks | Key files are `grammar_packages.nika` (the copy's name), `grammar_types.nika` (which copies are made), `check_core_call_filled` in `check_core_call.nika` (brackets) and `check_walked_copies_by_path` in `check_walked.nika` (names in findings, 979cddbf, 2026-12-26).
   - Fact: Package copies of walks | Findings added after the walk by `project_check_finished` (`keep` marks, `from`, NK1300) do not pass `check_walked_copies_by_path`; whether they can show a copy's name was not tested (979cddbf, 2026-12-26).
