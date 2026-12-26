1. **Cost:** waiting on tools. Two build and `lower-std` cycles, pre-push (about 6 min, 1088 expectations), and the filtered tests plus clippy (about 9 min). In turns, it was reading the checker to choose between refusing and propagating, and probing grammar shapes for the exemption.
2. **Looked up:** Part I 7.1, ADR-389 D5, Part II 10.2 on grammars, and that an option's default was already `NK2605`. In code: `may_fail_here`, `check_core_comptime_binding`, `check_defaults_computed_value` and the `check_core_expr_hold_a_task` guard.
3. **Checks:** old-binary probes, `lower-std` to its fixpoint, `test --known`, pre-push, seven `--filter` runs, clippy, `fmt`. Wasted: the first `lower-std` stopped on `with`, a reserved word; `--filter asset` matched no test; the first build cycle was repeated because I probed another package's grammar only after it.
4. **One change:** have builder.md ask that the probe matrix for a new refusal include the legal neighbours (`catch`, a grammar, another package's grammar) before the first build. That would have saved one cycle.
5. **Issue:**
   - `wrong I7`: it suspected the build-time program writer; the checker never asked whether the initialiser can fail.
   - `broke I5`: "refused (or propagate)" left the expected result open and cited no ADR or section.
   - `knowledge: Probes | A throwing call in a comptime fails the same way for the program's own functions as for std's, so probe with a local fn.`
6. **Traps:**
   - Fact: Core | `with` is a reserved word in Nikaia, so a local cannot be called that.
   - Fact: Lowering and lower-std | To learn what an expression can fail with, walk it between `check_core_expr_hold_a_task` and `check_core_expr_task_held` and read `state.flow.guarded` before the second call.
   - Fact: Probes | `host_runs_a_grammar` reads only a path's first segment, so `p::G::rule(..)` of another package is not seen as a grammar run.
7. **Work area:**
   - Fact: Build-time values | Key files are `check_core_comptime.nika` (bindings), `check_defaults.nika` (defaults), `check_host.nika` (`compiled_build_time_value`), `comptime_tree.nika` (the sub-program) and `crates/nikaia/src/grammar_run.rs` (grammar runs).
   - Fact: Build-time values | `nikaia test --filter comptime` runs 53 tests, `build_time` 12, `default` 19 and `grammar` 152, all green on 2026-12-24 at cb27ab12.
   - Fact: Build-time values | A grammar call as an option's or field's default overflows the compiler's stack, and a grammar `comptime` in a function other than `main` is NK1178 (2026-12-24, cb27ab12).
