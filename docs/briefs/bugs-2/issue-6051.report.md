Result: done
Tests: `--both-settings --filter fold --filter lambda`: 246 passed, 3 failed, the 3 being my own new tests, still unfinished during that run; afterwards `a_folds_written_running_type_is_kept`, `a_folds_running_u8_stops_at_its_end` and `a_folds_known_start_refuses_another_type` passed in both settings in their final form, and all three fail on the old compiler (`target/bins/2f096246e4de`)
Gate: green
Deviation: the known-defect file is not on this branch, so its test was written straight into `tests/compiler/tests/`, as the work order allows; whoever merges 0.0.1860 removes the file in `known/`. Also fixed `fold[(u8, i64)]((0, 0), …)`, where the bracketed type did not reach a tuple's open parts, and added a test for the kept refusal
Found: a program's own generic function drops the type a lambda writes: `fn twice[A](init: A, f: fn(A) -> A) -> A { return f(f(init)) }` with `println(twice(0, fn(a: u8) { a + 200 }))` prints 400 instead of stopping
Found: a program's own generic method does the same: `fn plain[A](ref self, init: A, step: fn(A) -> A) -> A` called as `walker.plain(0, fn(all: u64) { all + 2000000000 + 2000000000 })` stops with "attempt to add with overflow" instead of giving 4000000000
Found: a written lambda type that cannot fit an open number is accepted: over `let xs = [1, 2]`, `xs.iter().fold(0, fn(all: String, x) { all })` prints 0 and `xs.iter().map(fn(x: String) { 1 }).count()` prints 2
Found: a written tuple type that disagrees with a known part is accepted when another part is open: with `let s: i32 = 1`, `xs.iter().fold((s, 0), fn(all: (u8, u64), x) { (all.0 + 200, all.1 + 1) })` runs and its `.0` prints 401
Found: NK1343 "type annotations needed for `List<_>`" for `xs.iter().fold([], fn(all: Vec[u64], x) { all })`, also with `fold[Vec[u64]]([], …)`
Found: NK1343 "mismatched types" for `xs.iter().fold(null, fn(all: u8?, x) { 1 }) ?? 0`, also with `fold[u8?](null, …)`
Found: NK1343 "cannot add a float to an integer" for `xs.iter().fold[f64](0, fn(all, x) { all + 0.5 })`
Found: NK1343 "method takes 4 generic arguments but 1 generic argument was supplied" for `xs.par_iter().fold[u8](fn() { 0 }, fn(all, x) { all + 200 }, fn(a, b) { a + b })`
Found: `nikaia fmt` built from 2f096246e4 re-indents `check_core_args.nika` and `check_core_method.nika` as committed at HEAD, at blocks after a continued condition
Needs: none
Changelog: A type written on the running value of a `fold` or a parallel `fold`, as in `fold(0, fn(all: u64, x) { … })`, now types the start value and the result, where it was silently dropped before.
Issue: complete
Owner: none
Comment: none
Friction: the stale `target/fast/nikaia` and HEAD's formatter both re-indented unrelated lines in the two edited files, which had to be taken out again; a clippy run cut short by `head` had to be repeated
Pushed: local 5fa0bc2bcb36e1b1b19bf15097e86ead95553459
Commit: The type a lambda writes on a fold's running value is kept (Fixes #6051)
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_method.rs tests/compiler/tests/a_folds_known_start_refuses_another_type.nika tests/compiler/tests/a_folds_known_start_refuses_another_type.stderr tests/compiler/tests/a_folds_running_u8_stops_at_its_end.nika tests/compiler/tests/a_folds_running_u8_stops_at_its_end.stops tests/compiler/tests/a_folds_written_running_type_is_kept.nika tests/compiler/tests/a_folds_written_running_type_is_kept.stdout

> The last background check has finished, and it changes nothing: `5fa0bc2b` stands and #6051 is done. My report above is still complete.
