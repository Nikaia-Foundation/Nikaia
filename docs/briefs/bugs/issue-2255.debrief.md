1. **What cost the most.** Fault 3 took the most time: the default compiled, yet the program stopped at run time with "a default not computed yet". To find which pass threw the value away I rebuilt three times with debug prints and finally a backtrace. Knowing earlier that a program's own ledger infers its defaults from its own units alone would have saved about six turns.
2. **What I looked up that the brief could have handed me.**
   - Every place a default is computed: the checker (`check/host.rs`, given every file) and the ledger (`contracts::computed_literal` via `modules::own_ledger`, given only the program's own units).
   - How a test program reaches a dependency: the `compiler_tests` package in `tests/compiler/src`.
3. **Checks run.**
   - Ran: the probes, the new test on the fixed and the unfixed compiler, the `tests/compiler` filters `default` and `comptime`, the `--lib` unit tests, clippy, fmt, pre-push and the `lower-std` fixpoint.
   - Wasted: the whole `packages/yaml` run. `bounds` and `facade` were red already, which cost two more runs on the old binary to clear.
   - A slip: I ran `git restore --staged .` after pre-push. Nothing else was staged, so no harm done.
4. **One change.** builder.md should say how to trace which pass drops a value: a temporary `eprintln!` plus `std::backtrace::Backtrace::force_capture()` in the Rust host, removed before committing.
5. **What the issue lacked.**
   - `wrong I7`: it suspected the hand-back in `comptime_tree.nika`. The real causes were the dump's shapes in `grammar_run.nika`, a missing `use winnow_grammar::grammar;` in the dependency's module, and the ledger pass computing defaults without the dependency's units.
   - `broke I5`: there was no variant probe. An `i64` default calling into a dependency failed too, which would have shown at once that the gap is wider than structs.
   - `knowledge: Core | packages/yaml tests bounds and facade are red on develop's binary too (2026-11-22, old binary 85a75df3a3a8).`
6. **Traps.**
   - `Fact: Lowering | A comptime sub-program puts each dependency in a pub mod, and a use at the top of the program does not reach into it, so each module needs its own imports.`
   - `Fact: Core | A test program in tests/compiler reaches a dependency by writing use compiler_tests, with a pub item in tests/compiler/src/*.nika, and the test run rewrites nikaia.contracts and nikaia.derived, which then go into the commit.`
7. **For the next builder in this area.**
   - `Fact: Comptime defaults | Option defaults are computed twice, once by the checker (check/host.rs compute, every file) and once by the ledger (contracts::computed_literal from modules::own_ledger, now given the dependencies' units through infer_package_beside, f8c23910); the emitter reads only the ledger's.`
   - `Fact: Comptime defaults | One test of packages/yaml runs in about 40 s: target/fast/nikaia test --project packages/yaml --filter NAME (2026-11-22, f8c23910).`
