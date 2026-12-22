Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/lambda_plain_end_in_a_nullable_code_result.nika tests/compiler/tests/lambda_plain_end_in_a_nullable_code_result.stdout
Commit: A lambda handed for code with a nullable result wraps its plain ends in Some (Part I 2.3)
Body: Probe `fn run(long: fn(ref String) -> String? sync) -> String { return long("a") ?? "none" }` + `fn main() throws { println(run(fn(k) { k.clone() })) }` gave NK1343 (rustc: expected `Option<Text>`, found `Text`) at HEAD 1283eec70; it now prints `a` (Part I 2.3: a plain value stands in a nullable slot). Cause traced: `check_core_ops_lambda_tail_wrapped` (check_core_ops.nika) put the `Some` wrap (#1017) only on the last value of a lambda whose `let` declares its type; `check_core_args_lambda` (check_core_args.nika) never called it for a lambda handed to a program's own code parameter, and a plain `return v` got no wrap on either path (`let f: fn(i64) -> i64? = fn(k) { return k + 1 }` was NK1343 too). Fix: the helper also wraps each plain `return v` (`check_function_wrap_tail`), skips a result that names a type variable, and is called from the argument path where `declared_here`.
Fixes: #2665
Tests: new tests/compiler/tests/lambda_plain_end_in_a_nullable_code_result (9 shapes: text and i64 tails, `return` forms, branching and null-beside-plain ends, let-declared return) gave NK1343 on 7 shapes with $NIKAIA_OLD, now green under --both-settings; nikaia test --filter lambda (104), nullable (37), option (118), filter_map (1) green; pre-push green (expectations 984); lower-std fixpoint held (second build compiled nothing)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: check: a lambda handed for code whose result is `T?` wraps its plain last value and each plain `return v` in `Some`, as under a `let`'s type (#2665)
Issue: complete
Comment: none
Friction: none
Disk freed: none (project-tests cache 1.8G, disk 23G free, no new entry over 100 MB)
Reviewed: c36f01af387a0fabc07f5bb4ebf9cd704e20ca8c06f54adfe271be774287fb39
Pushed: local ac6f8f811e7d310bcacc16aa28431cd6de1736ba
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
