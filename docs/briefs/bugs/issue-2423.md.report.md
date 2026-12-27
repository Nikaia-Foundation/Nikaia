Result: done
Files: crates/nikaia-std/src/compiler/check_defaults.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_fold.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_defaults.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_fold.rs tests/compiler/tests/grammar_fold_init_binding.nika tests/compiler/tests/grammar_fold_init_binding.stdout
Commit: A grammar fold's init may be a binding beside it or a maker fn { … }: the binding is the first value, the maker is typed by what it hands back
Body: Cause traced: emit_fold.nika emit_fold took every Expr::Variable as a maker and wrote `fold_recording(N, m, …)` (rustc: expected FnMut(), found i64); check_defaults.nika check_defaults_fold typed a `fn { … }` init through check_core_expr, which gives no result type, so the accumulator was unknown (NK1245). Now check_defaults_fold types a closure init with check_core_lambda (handed nothing) and records a name that holds a known non-function value in the new fact fold_value_inits; the emitter writes it as `|| (m).clone()`, as #704 item 7 already does for a literal (tests/accepted/704_fold_struct_start.nika). Not refused: plain values are accepted on purpose (#704 item 7), so a binding is one too. Probe: `grammar G { rule WS = "" -> { }  entry rule top -> i64 = m:count(" ") r:fold(N, m, fn(_a, b) { b }) -> { r }  rule N -> i64 = "x" -> { 1 } }` with `println(f"{G::top("  xx")}")` printed NK1343 before and prints 1 now; with `fn { m }` it drew NK1245 before and prints 1 now.
Fixes: #2423
Tests: new tests/compiler/tests/grammar_fold_init_binding (--both-settings) ok, failed on $NIKAIA_OLD (NK1245 twice); grammar_emit_folds_the_emitter, par_fold_workers_refused_in_a_grammar, par_fold_limit_option ok; tests/accepted/704_fold_struct_start run prints `2 3` and `17`; packages/yaml builds; lower-std fixpoint unchanged; cargo fmt, clippy --all-targets clean; pre-push green
Gate: green
Deviation: none
Found: a grammar fold whose accumulator is text, handed back by a String rule, is NK1343 (rustc: mismatched types, `&str` into `nikaia_std::block::Text`, at the action `{ r }`) on the binary built from HEAD 2d14ef689 and on this fix alike: `grammar G { rule WS = "" -> { }  rule W -> String = s:until("x") -> { s }  entry rule top -> String = h:W r:fold(N, "q", fn(a, _b) { a }) -> { r }  rule N -> String = "x" -> { "x" } }` with `fn main() throws { let r = G::top("aaxx") catch { return }  println(r) }`; it should print `q` (Part II 10.7: the fold's result is the accumulator, and the rule returns String); with init `h` it gives the same NK1343; with step `fn(a, b) { a + b }` it is NK1102 "`fold` expects `step` to hand back `ref String` ... hands back `String`" (the accumulator is typed as a view); cause suspected in the text tiers of a fold's accumulator (text_tiers.nika, the fold's init taken as a view), not traced
Needs: none
Changelog: Grammars: a fold's init may be a binding beside the fold (`fold(N, m, step)`), which is the accumulator's first value like a literal, or a maker `fn { … }` (Part II 12.6), typed by what it hands back; both were refused or miscompiled before.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 3.4G, 8.8G free, no new entry over 100 MB)
Reviewed: 1e889e97f7f4beb5775ce7d5b8c780e170e3a6f4f198c5db56425cec0d046bed
Pushed: local 769f69dfb94342adc688f208d07903ab8678af42
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
