1. **What cost the most:** writing the test program, not the fix. It took three tries. First `fs::read_text(...)?` was a parse error (`fs::read_to_string(path, tmp)` is the form, with no `?`). Then `exe.len()` was refused under ADR-320. On top of that, `nikaia test --known` moved my first draft into `tests/` as passing because it had no `.stdout` beside it, so I had to move it back by hand.
2. **What I looked up:** how a test drives `nikaia migrate` on a scratch package. I found it in `migrate_views3_reads_package_tests_with_the_package.nika`, and the brief could have named it. I also looked up how a scratch file is read back (`fs::read_to_string(path, tmp)`) and the `Dependency::Rust` variant in `manifest.rs`.
3. **Checks:**
   - Useful: the reproduction against a copy without `[dependencies]`, the known-defect run before and after the fix, `--filter migrate_views3` under both settings, clippy, fmt, and pre-push.
   - Wasted: the first `--known` run, which passed for nothing.
   - Not new red, but it cost a run: pre-push's expectations step turned two tests red, and I spent a run on `$NIKAIA_OLD` to show they are already red on `develop`.
4. **One change that would have saved the most:** a line in builder.md saying that a known test needs its `.stdout`/`.stderr` written before the first `nikaia test --known`, because without one it "passes" and gets moved.
5. **What the issue lacked:**
   - `broke I5`: the Found had no runnable probe (manifest plus command plus output); I wrote my own.
   - `knowledge: Core | a test of a nikaia subcommand on a package builds it under fs::scratch() and calls process::run(env::current_exe()...), as the migrate_views3_reads_package_tests_with_the_package test does.`
6. **Traps the next builder will meet:**
   - `Fact: Probes | nikaia test --known moves a known test that has no .stdout/.stderr beside it into tests/ as passing, so write the expected output before the first --known run.`
   - `Fact: Core | a scratch file is read back in a test as fs::read_to_string(path, tmp) (no ?), and a text's length is s.bytes.len() or s.is_empty(), since .len() is refused (ADR-320).`
   - `Fact: Core | on 2026-12-20 at 3826c9d1a, pre-push's expectations step is red on a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again, both also red on $NIKAIA_OLD.`
7. **Work area:** `Fact: none`. The brief named no topic section, and the migrate adapter (`crates/nikaia/src/migrate.rs`, `keeps_in_package`) is small and has no figures to measure.
