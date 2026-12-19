1. **Most cost:** chasing the issue's suspected cause. I spent about 8 turns in `makes_a_buffer`, `made_here`, `call_origins` and `late_puts` before a variant matrix showed the trigger was the function's own `throws`, not the initializer. The build cycle took about 10 minutes of waiting.
2. **Looked up:** that the parser never builds `Expr::Try` for an implicit throwing call. Also that there are two statement loops in the emitter: `emit_stmt.nika` for blocks and `emit_function_body.nika` for `throws` bodies. The brief could have pointed to both.
3. **Checks run:** the issue's probe, a lowered-Rust variant matrix (`nikaia lower` on 4 shapes), the fails-before run of the new test, one build cycle, `--both-settings` on 2 tests, pre-push, fmt, and clippy on the lib. Wasted: the first `--tethers` run and the reading of `call_origins`. Neither could separate plan from emitter. Reading the lowered `.rs` could, and it was cheap.
4. **One change:** builder.md should say "before reading an issue's suspected code, lower the probe and 3–4 variants (toggle `throws`, the initializer, the mutation) and diff the `.rs`." It would have pointed at the emitter in 2 turns.
5. **What the issue lacked:**
   - `wrong I7`: the cause named `Expr::Try` in `makes_a_buffer`, but the parser builds no such node; the fault is in `emit_function_body.nika`, which skips `emit_stmt_late_puts`.
   - `wrong I1`: it said `String()` plus `push_str` and a non-throwing `src` both compile, but both fail inside a `throws` function.
   - `broke I7`: no settling check was given (comparing the lowered code with and without `throws` would have been one).
6. **Traps for the next builder:**
   - Fact: Probes | A lowering defect is split into plan and emitter by lowering variants with and without `throws`: a `throws` body is written by its own statement loop in `emit_function_body.nika`, not by `emit_stmt.nika`'s block loop.
   - Fact: Lowering | A per-statement hook added to the block loop in `emit_stmt.nika` (late puts, view-list drops, async joins) must also be added to the `throws` body loop in `emit_function_body.nika`, or `throws` functions silently miss it.
7. **For the next builder in this area:** Fact: none.
