1. **Most turns:** reading the emitter and checker to find where "never used" is silenced (`emit_holes.nika`, `emit_function.nika`, `emit_program.nika`), about six calls. In waiting, it was the compile cycle plus the test, clippy and pre-push rounds.
2. **Looked up:** which commit had already fixed the probe (found from the file's `git log`); where build-time functions get `#[allow(dead_code)]`; how `value_copies` is keyed; how a test pins a warning.
3. **Checks:** old/new binary probes, `lower-std` fixpoint, 56 `comptime` programs, 59 Rust tests, fmt, clippy, pre-push. Wasted: the first `--bless`, which wrote no `.stderr`; one `test --details` call, which needs `--known`; and a probe file in `/tmp`, which `probe.nika` refuses.
4. **One change:** have the driver run a `Found:` probe on HEAD before queueing and put the result in the brief. This run would have started as "pin it" with the fix for #3719 named.
5. **Issue:**
   - `wrong I7`: the suspected crossing check no longer refuses; the declared `String` is read as a view before it.
   - `knowledge: Lowering and lower-std | "Never used" warnings come from rustc, and the emitter silences them from facts.folded_comptimes, built_at_build_time and value_copies.`
6. **Traps:**
   - `Fact: Probes | A test program that only warns needs a .stderr beside it: without one nikaia test ignores the warnings and --bless writes none, so create an empty .stderr first, then bless.`
   - `Fact: Probes | scripts/probe.nika --file takes only a relative path below the working directory, so put probe files under target/, not /tmp.`
   - `Fact: Core | nikaia test --details works only together with --known.`
7. **Next builder in this area:**
   - `Fact: Comptime parameters | Arguments are bound in check_core_value_copies (check_core_comptime.nika), copies are written by emit_program_value_copies (emit_program.nika) and, for methods, emit_item_method_copies (emit_item.nika).`
   - `Fact: Comptime parameters | nikaia test --both-settings --filter comptime in tests/compiler runs the area: 56 passed, 2026-12-24, 088d0be5.`
   - `Fact: Comptime parameters | A method called only at build time is not seeded in emit_holes_built_at_build_time (it picks plain calls only), so it may still be warned "never used"; read from the code, not probed, 2026-12-24.`
