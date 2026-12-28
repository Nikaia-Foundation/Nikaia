1. **Most turns:** the stack overflow after I changed the `Reads` default. Internal sub-program lowerings go through `Reads::none()`, so they suddenly had a place and re-ran the option default from inside its own run. I needed gdb with a deduplicated backtrace to see the cycle. The sed rename, with its follow-up fixes to comment lines, came second.
2. **Looked up:** every caller of `Reads::none()` and which of them are internal lowerings, how `nikaia check` sets its directory (`reads_for_file` → `building_in`), and where the bundle and the scratch directory get written (`comptime_bundle_run`, `grammar_run_compile_and_run`).
3. **Checks run:**
   - Run: lower-std and its fixpoint, the touched `it` filters, the `tests/compiler` comptime filter, the new test with `--both-settings` plus once on the old binary, clippy, fmt, pre-push.
   - Wasted: the first `it` run piped through a grep that hid the failure (no "test result" line), and the `cargo test --lib` call with several filters, which cargo refuses.
4. **Change that would have saved the most:** builder.md should say that a stack overflow in a test is traced with `gdb -batch -ex run -ex 'bt -400'`, keeping only the non-parser frames run through `uniq`. It should also say that test-output greps must include `error: test failed`.
5. **What the issue lacked:**
   - `wrong I7`: the issue says `nikaia check` with no project reaches the `Reads` default. It does not (`reads_for_file` calls `building_in`), so its suggested `.nika` test passes on the old compiler.
   - `rules-gap`: the issue did not say that `Reads::none()` also serves the run's own sub-program lowerings (`Emitter::new`, `comptime_run`'s module body), where a place leads to infinite recursion.
   - `knowledge: Core | the run is root, so a read-only directory stays writable; an unwritable path is made by putting a plain file where the directory goes.`
6. **Traps for the next builder:**
   - `Fact: Core | Reads::none() means two things, "no reads" and "a run's own sub-program"; a place for the sub-program re-enters the run through check → compute_comptime → lowered_alone; use Reads::building_nowhere() there.`
   - `Fact: Core | cargo test --lib takes only one filter; run one call per module.`
