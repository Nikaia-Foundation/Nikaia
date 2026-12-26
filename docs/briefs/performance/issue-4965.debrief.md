1. **Most time:** two compiler cycles with a re-proving `lower-std`. The first took over 10 minutes. The second was needed only because my first draft missed `match m[1] { null => return, x => x }`. The most turns went on finding which existing mechanism already compares text as `str`.
2. **Looked up:** where text comparison is decided (`check_core_ops_equal`, `lent_text_params`, `ordered_texts`), what `map_read_sites` and `std_gets` hold, and how the emitter uses `compared_views`.
3. **Checks:** about 100 probe shapes on the old and new binary, `--known`, ten `--both-settings` filters, `it units::`, clippy twice, fmt, the fixpoint and pre-push.
   - **Wasted:** the first clippy run (`head` hid its result), `nikaia-compiler --lib` (0 tests), overlapping filters (`compared`/`compares`, `_get`/`map_get`), and the first matrix run (bad `use` line in my probes).
4. **One change:** have `builder.md` say that a probe matrix varies the read (`get`, `first`, `last`, brackets) against the form (`??`, chain, `if`, `match`, in place, renamed, proved set). That would have saved the second cycle.
5. **Issue lacked:**
   - `wrong I7`: the suspected `check_owned_text` test explains one spelling only. I judged this from the code and the failing shapes; I did not run the issue's settling check (dropping the test).
   - `broke I7`: the sibling shapes that also fail (chain, `if`, `match`, `last`, structs) were not traced.
   - `rules-gap`: #4554, #4630 and #4885 were named as possible duplicates without their text, so I could not compare them.
   - `knowledge: Lowering and lower-std | A text binding that is a reference below goes into flow.lent_text_params, and comparisons and + then read it as str.`
6. **Traps:**
   - `Fact: Core | nikaia fmt on check_core_ops.nika rewrites the whole file (#4100), so save a copy first and put it back.`
   - `Fact: Lowering and lower-std | A *-deref of a text side fails where the tiers made it &str, so compare through ordered_texts (AsRef) instead.`
   - `Fact: Probes | for i in 0..<2 with l.get(i) ?? continue can fail with NK1343 "type annotations needed" on its own, so use 0..<l.len() in probes.`
7. `Fact: none`
