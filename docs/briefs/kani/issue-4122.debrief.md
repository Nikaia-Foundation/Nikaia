1. **What cost the most:** following the issue's suspected cause, Cargo's fingerprint. It took about 8 turns of reproducing the bug and reading timestamps before strace showed the wrapper called only `kani-compiler -vV` and never compiled. My first loop also passed `NIKAIA_KANI_WEAKEN=` set to an empty string, which means no weakening, and that cost one extra round.
2. **What I looked up that the brief could have handed me:** the rustc store in `project_drive.nika` (`project_drive_rustc_store` / `_outputs` / `_reused`, ADR-021 D14), and how to drive the wrapper by hand with `NIKAIA_RUSTC_WRAPPER`, `NIKAIA_GEN_DIR` and `NIKAIA_WRAPPER_TRACE`. I learned the second from `rustc_runs_once_on_the_same_rust.nika`.
3. **Checks run, and which were wasted:**
   - Useful: the repro loops, strace, the new test against the unfixed binary, one build cycle plus a fixpoint build, the store tests, the `--kani` tests, fmt, `pre-push`, and clippy on `nikaia-compiler`.
   - Wasted: the `CARGO_INCREMENTAL=0` experiment, which ruled out incremental compilation but cost two Kani rounds.
4. **One change that would have saved the most:** a Core line saying the wrapper has its own output cache, the rustc store, beside Cargo's fingerprint. Then "stale build" points at both from the start.
5. **What the issue lacked:**
   - `wrong I7`: the suspected Cargo fingerprint was false. Cargo reran the wrapper, and the store's hit restored only the outputs the arguments name.
   - `knowledge: Core | a stale build artifact can come from the wrapper's rustc store (ADR-021 D14, keyed by the emitted Rust and the arguments), which restores only the outputs the arguments name`.
6. **Traps the next builder will meet:**
   - Fact: Core | `strace -f -e trace=execve -o F nikaia test ...` shows at once whether the wrapper really ran the compiler or got a store hit (only a `-vV` call means a hit).
   - Fact: Tests and the gate | the wrapper can be run by hand without Cargo: `NIKAIA_RUSTC_WRAPPER=1 NIKAIA_GEN_DIR=… NIKAIA_CACHE_DIR=… NIKAIA_WRAPPER_TRACE=… nikaia STUB-RUSTC --crate-name p --crate-type bin --emit=dep-info,link --out-dir D src/main.nika`; a sh stub stands in for rustc if it answers `-vV` with real `rustc -vV`.
7. **For the next builder in this area:**
   - Fact: Kani | `nikaia test --kani` writes its Kani build to `<test-place>/project/target/nikaia/build/kani-target/`, and the goto models are `build/program_test/*/out/*.symtab.out`; their mtimes show whether Kani's compiler really ran.
   - Fact: Kani | `env NIKAIA_KANI_WEAKEN=pick nikaia test --kani --project tests/compiler --filter a_contract_harness_is_verified_by_kani` gives a refused verdict in about 7 s warm (2026-12-19, b0161f00b); setting the variable to an empty string means no weakening.
