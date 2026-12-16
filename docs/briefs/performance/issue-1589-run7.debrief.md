1. **Most turns:** the escape walk in `check_function_shrunk_leaves`, written before the summary. My probes drew NK1131, NK1301 and NK1214, and a helper I called (`method_name_of`) did not exist. After that, the full lower-std/build cycle took one long wait. I also had to dig the issue's original `given` probe back out of the transcript, because the summary no longer held the issue text.
2. **Looked up:** where `nikaia run` puts the program binary (`~/.cache/nikaia/run/<name>-<hash>/target/nikaia/fast/main`), the text of D2 and the list of put methods (`puts_its_argument`), and how a program test checks lowered Rust (the `toolchain()` helper).
3. **Checks run:** one cycle (lower-std, build, fixpoint); the new test with its bless, `--both-settings` and fails-before runs; six `tests/compiler` filters; the task-block unit tests; fmt, clippy and pre-push; memcheck, massif and callgrind on the program and on hand-written Rust. Wasted: none really. The hand-Rust callgrind comparison mostly measured the debug run bundle.
4. **One change:** the brief should say how D2's remaining push case lowers today on HEAD (tether vs refusal). I re-probed it, found the issue's claim stale, and only then knew the item belongs in the text tiers.
5. **What the issue lacked:**
   - `wrong I5`: "`all.push(line[m + 1..])` is NK1102 today" is false on HEAD. It lowers to `Vec<&str>` with the caller's `__keep` tether.
   - `knowledge: Lowering | nikaia run builds a file's program at ~/.cache/nikaia/run/<name>-<hash>/target/nikaia/fast/main, which is the binary to give valgrind.`
   - `rules-gap`: no stop threshold or target figure for the D2 measurement, so it was unclear whether +20 % Ir for −85 % peak heap is acceptable.
6. **Traps for the next builder:**
   - `Fact: Lowering | A program built by nikaia run links a debug run bundle, so its Ir against hand-written Rust is dominated by task_block tally/current thread-locals; compare alloc counts and peak heap, not Ir.`
   - `Fact: Core | A cut of an owned local pushed into a caller's Vec[String] is inferred as a view list tied to the caller's frame keep, not refused, so "owned slot" cases need the text tiers, not the emitter.`
