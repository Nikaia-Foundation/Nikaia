Result: done
Files: crates/nikaia/src/emit/mod.rs crates/nikaia/src/sysroot.rs
Commit: The emitter reads a package's map seeds once, not once per file
Body: `lower_package_in_book` reads the package's map seeds (`Seeds::read_with` over all its files) once, lazily in a `OnceLock` beside the graphs, by the first file the cache does not answer, and hands a clone to `emit_std_items_against_at` (new `Option<Seeds>` argument); `Emitter::with_contracts` takes them instead of reading over `beside` plus the file. `None` (a file lowered with its tests, every other caller) reads them in the emitter as before. Seeds' reading and analysis unchanged; the file order of `all` (the file last) does not change the output: a cold `lower-std` of a HEAD copy writes every lowered file of crates/ and packages/ byte for byte as committed. Cold `lower-std --sysroot` of a `git archive HEAD` copy at 23d3c8806, `NIKAIA_LOWER_TIMES=1`, fresh salt, 4 cores, same machine, compiler package: before (HEAD binary) files 63.7 s, emit 194.6 s, check 51.2 s, whole run 3m07s wall / 8m42s user; after files 44.0 s, emit 101.1 s, check 66.3 s (summed over threads), whole run 2m53s / 7m39s user.
Fixes: #4164
Pushed: local 3af0de99b4a665215f893b26229a28c1d967c8b7
Tests: cold uncached lower-std of a HEAD copy with the new binary: `diff -r` of crates/ and packages/ against `git archive HEAD` empty; `nikaia test --both-settings --filter keyed` 5 passed, `--filter hash` 28 passed; `cargo test -p nikaia --lib sysroot:: emit::` 9 passed; clippy -D warnings clean; pre-push green (expectations 965 tests green)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: scratch HEAD copies removed; target/nikaia-project-tests 599M, disk 46G free
Reviewed: 04bc3d65bbd75a22263f72bf56e15357acf477f91d7e9604381e6e1f96e46369
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
