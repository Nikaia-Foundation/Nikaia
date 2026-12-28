1. **Cost:** a hanging rustc took about 50 minutes over two builds, until `gdb` named LLVM's loop pass on `CheckFacts::heap`. After that came five or so build and `lower-std` cycles, and choosing a design (dropped: `Box<dyn FnMut>`, merging in the emitter).
2. **Looked up:** that #4910 (a9bffe3376) and #5522 now keep every choice of function values, and that a spread's call is read again after the check (`spread.nika`, `node_numbers.nika`, `read_spread` in `modules.rs`).
3. **Checks:** probes, new tests on old and new compiler, filtered tests in both settings, clippy, unproved, warnings, `it` units, pre-push. Wasted: the separate warnings runs (10 and 6 minutes, pre-push counts them again), and one cycle because I ran unproved only after the build and fixed one of its sites wrongly.
4. **One change:** `builder.md` should say to run `unproved.nika -- --check` right after the first `lower-std` that passes, before the build cycle.
5. **Issue:**
   - `wrong I7`: the probe printed 4 on `develop`; the `std` half and the NK2101 refusals were what remained.
   - `knowledge: Lowering and lower-std | A choice between lambdas at a parameter that only runs its code is written as one lambda by the numbering pass (written_choice.nika), after the checker notes it in facts.spreads.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A nikaia-compiler build past 10 minutes with one busy lto thread is LLVM stuck, not slow: gdb -p PID names the pass.`
   - `Fact: Probes | Run a Found's probe again exactly as the report quotes it: a shortened copy of mine passed where the original failed.`
   - `Fact: Lowering and lower-std | A closure that must outlive a block-local number without move can read it through a &'static i64, since Rust then captures the constant, not the local.`
7. **Same area (new topic, Choices between lambdas):**
   - `Fact: Choices between lambdas | Key files: written_choice.nika, spread.nika, node_numbers.nika (numbers_args, numbers_choice_out), check_core_args_choice_noted, emit_stmt_chosen_let; kept choices are in check_core_leaves.nika.`
   - `Fact: Choices between lambdas | Check with nikaia test --both-settings --project tests/compiler --filter a_choice: 31 passed, 2026-12-27, run of #5263.`
   - `Fact: Choices between lambdas | Still kept, not lent: an arm that binds a name, or a null test, where the condition calls something, and a choice of named functions only (2026-12-27, a49ac42ca2).`
