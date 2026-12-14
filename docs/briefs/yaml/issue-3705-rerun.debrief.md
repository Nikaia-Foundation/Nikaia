1. **Most time:** the callgrind noise. Cut 2 removed three imports yet counted 2.7k Ir more, and it took a function-level diff to see that `pthread_getattr_np` (Rust's stack-guard setup, which reads `/proc/self/maps`, ~97k Ir) moves by up to ±2.5k with each binary's layout. Second: hand-building `load.off` and `load_saphyr` outside `bench.nika`. Also lost a turn when `join` resolved to a bench binary on `PATH`.
2. **Looked up:** how `bench.nika` builds and counts (its manifest, `RUSTFLAGS`, the `small()` input), where the generated `main` lives (`target/nikaia/gen/<pkg>/<pkg>.rs`), what #3711 already did (`git log`), and the existing nm test. A brief could have pointed at all four.
3. **Checks run:** the scratch std copy with `NIKAIA_SYSROOT` (about 40 s per variant, the most useful one); imports via `nm -D`; objdump call edges; one build plus clippy; the extended test, before and after; 4 `rt_*` and 3 abort tests; pre-push. **Wasted:** `cargo test -p nikaia-std --lib` (no tests left there), two NK-refused panic probes, and the hunt for a `SHOWN_VAR` test.
4. **Brief change:** tell a cost run to compare callgrind totals together with `pthread_getattr_np` and judge the remainder, and to try runtime cuts on a `git archive` std copy through `NIKAIA_SYSROOT` before touching the tree.
5. **What the issue lacked:**
   - `knowledge: Measuring | a startup Ir comparison of two binaries must split out pthread_getattr_np, whose cost follows each binary's memory layout by ±2.5k.`
   - `rules-gap: the Done when's Ir criterion gave no measure command for one case (bench.nika runs every suite); a short build-and-count recipe would have saved 5 turns.`
   - `wrong I7: the issue's 15k ld.so estimate assumed 900 Ir per import; the remaining gap at 753bd93d9 was 3.9k, and half of it was runtime startup (Runtime::build, getenv), not imports.`
6. **Traps:**
   - `Fact: Measuring | pthread_getattr_np (Rust main's stack guard) costs ~95k Ir and moves ±2.5k by binary layout, so subtract it before comparing two programs' totals.`
   - `Fact: Core | a bare join in the shell can resolve to a Nikaia bench binary on PATH; call /usr/bin/join.`
   - `Fact: Lowering and lower-std | a std-runtime-only change is measured in ~40 s by building the program with NIKAIA_SYSROOT=<git archive copy>/crates after editing the copy, with no compiler rebuild.`
7. **For the next builder here:**
   - `Fact: Measuring | yaml load small at 0a37c6e3 (2026-12-14): load.off 714,707 Ir vs saphyr::Yaml 715,159, 75 vs 62 dynamic imports, valgrind --tool=callgrind BIN in/small.yaml, both run from one directory.`
   - `Fact: Measuring | the startup costs left in a yaml load (2026-12-14, 0a37c6e3) are about 2.1k Ir of thread-local destructor registration (exec STARTED, cleanup Parked, task_block Spares/Owner) and 400 Ir of thread::current for exec::HERE.`
