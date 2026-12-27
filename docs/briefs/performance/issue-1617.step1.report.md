Result: done
Files: crates/nikaia-std/src/compiler/check_reads.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_ops.nika crates/nikaia-std/src/compiler/lowered/check_reads.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_ops.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_function_named_repeat_takes_its_text.nika tests/compiler/tests/a_function_named_repeat_takes_its_text.stdout
Commit: a function of the program's own called repeat takes its first argument as written, not as a usize count
Body: The emitter wrapped argument 0 of every call named `repeat` in `nikaia_std::count::of(..)` (`is_count` in emit_ops.nika, matched by name), so fasta's `fn repeat(sequence: String, n: i64)` called as `repeat(alu, n * 2)` was an NK1343 internal error (`String: Of` not satisfied). `str::repeat` now joins the checker's list of entries that take a count in usize (`check_counts_first`, check_reads.nika, by the entry the call resolved to, ADR-293 D20), and the name test `is_count` is gone; `"ab".repeat(width)` still lowers to `count::of(width)`. Test a_function_named_repeat_takes_its_text: a free function and an own method named `repeat`, and `str::repeat` with a variable count; it fails on the unfixed compiler with NK1343 `compiler_tests::String: Of`.
Tests: new test passes (--both-settings) with the 3 tests/compiler programs that call .repeat(), failed before (NK1343); it overflow:: literals:: 71 passed; lower-std fixpoint (a second build and lower-std changed nothing); cargo fmt, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A function or method of a program's own called `repeat` takes its arguments as written; only `str::repeat`'s count is converted, by the entry the call resolves to (it was an internal error)
Part: #1617
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Pushed: local 26082de77048766a85af185c44675fe4e858fa91
