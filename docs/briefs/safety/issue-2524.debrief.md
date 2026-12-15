1. **Most turns:** the catch emission. A catch directly around `db::raw(...)` first drew NK1134, then was emitted as a plain `match {Ok/Err}`. Next, matching a struct pattern in the boxed catch hit two existing defects. Each needed a build-and-probe cycle. The rustc borrow error on returning `db::Raw` built over a temporary also cost a test rewrite.
2. **Looked up:** how a checker `CheckGuarded` decides NK1134 (`fallible`/`thrown`), and the root codes in `raw_paths` (-1 markup, -2 sql). Also how project_check fills `raw_path_checks` only under warn, and that `CheckWorld` had no raw-sinks setting. Finally, which `member_of`/`error_kind` path opens a boxed error. The brief could have named `check_may_fail.nika` and `emit_misc.nika emit_catch_nests_a_failure` as touched files.
3. **Checks run:** the build, the lower-std fixpoint, the 3 new tests on HEAD and on `$NIKAIA_OLD`, the 17 raw-sink programs, the packages/db tests, examples/escaping, `--lib contracts::`, fmt, clippy and pre-push. None was wasted. Several probe cycles on the struct-pattern catch were wasted, since those were existing defects and not mine.
4. **One change:** in builder.md, say that a new error a construct can throw needs three places changed together: throws inference, the checker's guarded set (NK1134), and the catch-nesting test in the emitter. Changing only one gives three separate failures.
5. **What the issue lacked:**
   - `broke I7`: the issue did not say the checker must learn the raw-sinks setting (NK1134 on a direct catch). No file or function was named for it.
   - `rules-gap`: the issue did not name the interprocedural shape (an outside part passed as a parameter), which D7 leaves undecided. It became a Found with "no decision yet".
   - `knowledge: Lowering | db::Raw borrows its text, so a function cannot return one built over a temporary f-string (rustc borrow error); keep the f-string in a local that lives as long as the value.`
6. **Facts (traps):**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr/.stdout; create an empty file first, then bless.`
   - `Fact: Lowering | An emitted std String inside a generated block can mismatch rustc's expected String; wrap it as ::std::convert::Into::into(...).`
   - `Fact: Lowering | In a catch that nests its failure (the boxed form), a struct-pattern arm of an own or a package's error does not compile (NK1343); print {error} instead until the defect is fixed.`
7. **Work area (raw sinks):**
   - `Fact: Raw sinks | Under warn, prover_walk.nika raw_sink_checked_parts records the checks, project_check.nika keeps them, and emit_expr.nika emit_raw_sink_checked emits them; throws.nika raw_sink_error and check_may_fail.nika a_raw_sink_checked must agree on the error type (2026-11-22, fd184190).`
   - `Fact: Raw sinks | The Rust flag contracts::raw_sinks_are_warn(), set by project.rs Settings::sinks, is how throws inference and the checker learn the setting (2026-11-22, fd184190).`
