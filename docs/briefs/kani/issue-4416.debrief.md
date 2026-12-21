1. **What cost the most:** working out why the path was refused, and then the NK1308 warning. The issue doesn't name the guard. It is `is_below && is_operand` (ADR-raw-sinks-1 D18). Then I had to find out that D20 (the `.allow.toml` file) is decided but nothing reads it yet. That took about 5 turns.
2. **Looked up:** what `is_operand` and `is_below` do (`raw_sinks.nika`, `paths.nika`), `fs::canonical` and how `Root::Dir` behaves, and ADR-raw-sinks-1 D20. The brief could have named D18 and D20.
3. **Checks run:** `check`, the new test (relative vs. absolute run, and once against the old tool), the five tests that name the tool, and pre-push. The first run of the new test was wasted: it had no `.stdout` yet, so it passed without checking anything. I blessed it, then re-ran.
4. **One change:** builder.md could say that a new program test without a `.stdout` passes without checking anything, and to bless it first and read the output.
5. **What the issue lacked:**
   - broke I7 (the cause is not given): the refusal comes from the `path::is_below(project) || !process::is_operand(project)` guard at `tools/kani.nika:319`.
   - rules-gap: the issue doesn't say that allowing outside paths runs into ADR-raw-sinks-1 D18 and D20 (NK1308).
6. Fact: Core | A program test with no `.stdout`/`.stderr` beside it passes with nothing compared; run it with `--bless` and read the output before trusting it.
   Fact: Scripts | ADR-raw-sinks-1 D20's `NAME.allow.toml` beside a script is decided but nothing in `crates/` reads it yet (2026-12-20, 1725f2ac), so an allowance there does not silence NK1308.
   Fact: Scripts | To give a child process an absolute path that the D18 rule refuses as an argument, run the child with `dir: path` and pass `.`; read files under `fs::Root::Dir(path)`.
7. Fact: Kani | `tools/kani.nika`'s tests are `tests/compiler/tests/kani_driver_*.nika`; `cargo-kani` is installed here, and one test run takes about 35 s (2026-12-20, 1725f2ac).
