1. **Cost:** waiting on two background runs (`lower-std`, build and `test --known`; then clippy and pre-push with 1334 expectations). In turns, it was my own probe file: four rounds of syntax slips (a trait default body, `throws` before the result type, `Log.make`, `spawn`).
2. **Looked up:** where a method call's name is written (`emit_core_calls.nika`, near line 5524), that `escaped_name` in `emit_misc.nika` is the helper, that `T::m` as a value becomes a method call (`named_steps.nika`), and how a known-defect file looks.
3. **Checks:** warnings, `lower-std` with both binaries, build, `test --known`, five related test filters in both settings, clippy, pre-push. Partly wasted: the `reserved_word` and `rust_keyword` filters, which don't touch the change, and `nikaia fmt` on copies, which mostly showed old formatting differences.
4. **One change:** have `builder.md` say to grep the emitter for names pushed without `escaped_name` when rustc reports a reserved word. That leads straight to the cause.
5. **Issue:** I judged these from the rules quoted in my prompt; I did not open `docs/issues.md`.
   - `broke I7`: it says "cause unknown", though `nikaia lower` on the probe shows `fn r#gen` beside `log.gen()`. My report said `complete`, which was too generous.
   - `rules-gap`: its only probe has the call inside an `f"…"`, which hides that every direct call failed.
   - `knowledge: Lowering and lower-std | A method name reaches Rust in emit_core_method_call_body (emit_core_calls.nika), and a grammar fold's merge in emit_fold_merge (emit_fold.nika).`
6. **Traps:**
   - Fact: Lowering and lower-std | Any source name the emitter pushes into Rust text must go through `escaped_name` (`emit_misc.nika`), at the use as well as the definition, or a name like `gen` or `move` is NK1343.
   - Fact: Probes | `throws` follows the result type (`-> i64 throws`), an associated function is called `Log::make()`, never `Log.make()`, and `spawn` is a plain name.
   - Fact: Probes | `scripts/probe.nika -- --file` refuses an absolute path; for a scratchpad file, run `nikaia run F.nika` in its directory.
7. Fact: none
