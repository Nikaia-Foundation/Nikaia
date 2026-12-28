1. **What cost the most time:** the two cold `lower-std` measurements, about 3 minutes each. I waited out the first one without building, so the build would not skew its wall-clock figures. Turns were few.
2. **What I looked up:** how to get an uncached run, which the facts already cover (`NIKAIA_LOWER_CACHE_SALT` plus `--sysroot X/crates`). I also checked that the `seeds` module is `pub(crate)`, so `sysroot.rs` can call `Seeds::read_with` directly without a new function.
3. **Checks run:** the before and after cold `lower-std` (needed), `diff -r` of the copy against `git archive HEAD` (needed), the `keyed` and `hash` test filters, the `sysroot::`/`emit::` unit tests, clippy and pre-push. The test filters were nearly wasted: they go through the `None` path, which is the old code unchanged. The cold-run diff was the real proof.
4. **One change that would have saved the most:** the brief could say "a byte-identity check of `lower-std` is the cold `--sysroot` copy run you already do for the before figure, then a `diff -r` against `git archive HEAD`". That would have saved working out the order of the steps.
5. **What the issue lacked:**
   - `knowledge: Measuring | a cold lower-std of the whole sysroot copy took 3m07s wall at 23d3c8806, and the per-package figures sit at the second-to-last "lower-std: files" block of the log.`
   - `wrong I5: the issue's before figures (77.1 s files / 221.9 s emit) did not reproduce on this machine: 63.7 s / 194.6 s at the same commit.`
   - `rules-gap: the hasher test set the issue names (174 programs, both settings) does not reach the changed path, so it proves nothing for a lower-std-only change.`
6. Traps for the next builder:
   - `Fact: Measuring | the summed "check" time of lower-std went up (51→66 s) after the emit got cheaper; I did not measure why (likely contention between the threads), so compare files/emit, not check, across a change to the emit.`
   - `Fact: Lowering and lower-std | a package-wide value that every file of lower_package_in_book needs goes in a OnceLock beside "facts", filled by the first uncached file, and is skipped for files lowered with their tests (tests.is_some()).`
7. For the next builder in the same work area:
   - `Fact: Measuring | the compiler package's lower-std costs at 3af0de99 (2026-12-19, cold, 4 cores): files 44.0 s, emit 101.1 s, check 66.3 s, ledger 83.8 s; at 23d3c8806, files 63.7 s, emit 194.6 s; command: NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=<new> nikaia lower-std --sysroot <git-archive copy>/crates.`
   - `Fact: Measuring | the next hot spots after #4164 are the ledger (83.8 s wall at 3af0de99) and check::walked; neither was sampled after this change.`
