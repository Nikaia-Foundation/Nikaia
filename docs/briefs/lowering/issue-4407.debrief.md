1. **Most cost:** the measurements. My first baseline used `--sysroot $copy` instead of `$copy/crates`. Then a baseline with the checkout's std showed only a 2.0 s wait, not the issue's 15 s. Only after I set `NIKAIA_SYSROOT` to the copy did the bundle really build cold. Each cold `lower-std` pair costs about 4 minutes.
2. **Looked up:**
   - The bundle is cached once per machine, keyed by std's path and mtimes. That is why a copy does not make it cold unless `NIKAIA_SYSROOT` points into the copy.
   - `BuildTimeDir` keeps one `OnceLock` per instance, and there are many instances.
   - `host_folds` decides which comptime values need the bundle (calls of functions and methods).
   - The hook points: `lower_package_in_book` after parse, and `project.rs` `inferred()`.
3. **Checks run:**
   - The build cycle with its fixpoint, `cargo check`, clippy, the unit tests (`sysroot::`, `project::`, plus `comptime_run::` and `modules::`, which hold none), `--filter comptime` with both settings (46 passed), pre-push, the cold before/after pair and `diff -rq`.
   - Wasted: the `--sysroot` slip and the warm-std baseline (two cold runs). The unit-test filters `comptime_run::` and `modules::` matched no tests.
4. **Change that would have saved most:** the issue's *Measure* line should give the exact cold command, with `NIKAIA_SYSROOT=$copy/crates` and `--sysroot $copy/crates`.
5. **What the issue lacked:**
   - `wrong I5`: the issue gives 14 to 15 s for logic's `check sv_num`. That only holds when the std path is new; with the checkout's own std it is 2.04 s (40777909c, 2026-12-20).
   - `broke I3`: no measure command as run.
   - `knowledge: Core | the bundle record is per machine and fingerprinted by std's path and mtimes, so a git-archive copy builds cold only with NIKAIA_SYSROOT set to it`.
6. **Traps for the next builder:**
   - `Fact: Core | lower-std --sysroot does not set NIKAIA_SYSROOT; the bundle's std stays the checkout's unless you export it.`
   - `Fact: Lowering | a static named AHEAD already exists in comptime_run.rs (a thread-local); choose another name.`
7. **For the next builder in this area:**
   - `Fact: CI and caches | cold lower-std, measured: export NIKAIA_SYSROOT=$copy/crates NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=new; nikaia lower-std --sysroot $copy/crates.`
   - `Fact: CI and caches | 2026-12-20, HEAD 40777909c → d779cd82: cold lower-std wall 119.6 → 110.1 s; logic files 16.06 → 1.67 s, check 17.50 → 3.10 s, check sv_num 14.98 → 0.63 s; logic ledger panics about 15 to 19 s is prover work, not the bundle.`
   - `Fact: CI and caches | not in the report: in check/build/test the bundle worker started ahead is never joined, so a run that never asks for the bundle can exit while Cargo is still building it; only lower-std joins it at the end (comptime_run::ahead_ended); asset(...) calls count as code and start it needlessly.`
