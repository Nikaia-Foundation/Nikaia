1. **Most time:** the first fresh-workshop count under callgrind hung for about 12 minutes on the io_uring wait. Then a plain `kill` did not stop `valgrind.bin`, and its late exit notification muddied the output.
2. **Looked up:** where the workshop lives (`grammar_run::Workshop`, `Reads::default()` in `assets.rs`). Also that the bundle is already built once per machine (`comptime_bundle.nika`), `NIKAIA_CACHE_DIR`, `specbook::workshop()`, and the test that pins D19's refusal. A three-line *Locations* list in the issue would have covered all of it.
3. **Checks run:** callgrind on literal, hit and fresh workshop, run twice; parallel runs, first fresh, then fully cold. Wasted: the hung run, and the first parallel cold run, where `&` bound only to `echo` so the three checks ran one after another.
4. **Biggest saver:** a line in builder.md's *Measure* rule saying that any count of the compiler itself, not just of a Nikaia program, needs `NIKAIA_RUNTIME_CONFIG` with `io-method = "blocking"`.
5. **What the issue lacked:**
   - broke I9: no *To build* list.
   - wrong I7 (premise): "a workshop held in memory" assumes the bundle is built per workshop. Since #1705 it is built once per machine in the user cache, and loose-file builds already have a workshop there.
   - rules-gap: for a spike whose *Done when* is "the issue holds X", nothing says how a builder without GitHub hands X over (`Comment:` is described for other issues).
   - knowledge: Measuring | the fully cold case (Cargo building about 75 crates) cannot be counted under callgrind in one run, and there is no `perf` here.
6. **Traps the next builder will meet:**
   - Fact: Measuring | counting `nikaia check` or `run` under callgrind needs `NIKAIA_RUNTIME_CONFIG` pointing at a file holding `io-method = "blocking"`, or it hangs silently on io_uring; stop a hung `valgrind.bin` with `kill -9`.
   - Fact: Measuring | `NIKAIA_CACHE_DIR=/dev/shm/X` gives a fresh, RAM-backed cache for a cold or warm count without touching `~/.cache/nikaia`; a cold one holds about 369 MB.
   - Fact: Core | in bash, `for …; do cmd; echo "exit $?" >> f & done` backgrounds only the `echo`; wrap the pair in `( … ) &`.
