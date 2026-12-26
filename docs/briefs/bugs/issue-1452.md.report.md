Result: done
Files: crates/nikaia-std/src/compiler/check_arguments.nika crates/nikaia-std/src/compiler/check_core_call.nika crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/lends.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arguments.rs crates/nikaia-std/src/compiler/lowered/check_core_call.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/keeps.rs crates/nikaia-std/src/compiler/lowered/lends.rs tests/compiler/tests/a_method_text_option_is_lent.nika tests/compiler/tests/a_method_text_option_is_lent.stdout tests/compiler/tests/a_method_text_option_it_keeps_moves.nika tests/compiler/tests/a_method_text_option_it_keeps_moves.stderr tests/compiler/tests/an_integer_literal_to_an_option_of_no_integer.nika tests/compiler/tests/an_integer_literal_to_an_option_of_no_integer.stderr
Commit: Options: an integer literal to an option of no integer is NK1106, and a method's text option it does not keep is lent
Body: (1) check_arguments: an option whose value is an integer literal (new flow.option_integers, filled at the function call in check_core_call and through method_passed at the method call) is typed `i64` where the option takes no integer (`no_integer_is`, as at a parameter, #471) and refused NK1106 naming the declared type (`String`, not the lent view). (2) lends_option no longer leaves out methods: an own method's `String`/`String?` option it does not keep is lent as its parameters are (lends_with, ADR-views-v4 D1, D17), but for the options of a method named as a function value, which keeps_by_value now adds to `by_value`. No ledger method has a plain `String` option, so library entries are unchanged; lower-std fixpoint unchanged outside the edited files.
Fixes: #1452
Tests: new an_integer_literal_to_an_option_of_no_integer (.stderr, function, method, std method `from: 3`; NK1343 rustc errors on the old binary), a_method_text_option_is_lent (.stdout, prints `o` after the call; NK2105 on the old binary, which moved the name), a_method_text_option_it_keeps_moves (.stderr, NK2105 stays for a kept option); nikaia test filters option/lend/lent/keep/by_value/function_value/method: 370 passed, 0 failed; lower-std fixpoint; cargo fmt --check; pre-push green
Gate: green
Deviation: none
Found: A `String?` option (function or method) read with `??` or `?.` counts as kept, so the name handed to it moves: `fn maybe(x: i64; label: String? = null) -> String { return f"{label ?? "-"}{x}" }` with `let o = made()` (`fn made() -> String { return f"own{1}" }`), `println(maybe(1; label: o))` then `println(o)` gives NK2105 "passed as the option `label` of `maybe`, which keeps it"; `let n = label?.bytes.len() ?? 0` the same; `if label == null { 0 } else { 1 }` is lent and prints `11`/`own1`; expected: lent, as the body only reads it (#1729, ADR-282 D5); suspected the keeps inference (kept_by uses in keeps.nika) reading `??`/`?.` on a nullable as a move, cause unknown
Needs: none
Changelog: Options: an integer literal given to an option of no integer (`f(1; on: 3)`, `p.g(on: 3)`) is NK1106 naming the option and its type, no longer a rustc NK1343; a method's `String` option it does not keep is lent as a function's is, so the name handed to it stays usable.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 485M, disk 20G free, no new entry over 100 MB)
Reviewed: 929abd6dc9529270be369b176bb8e5022a14e0c6a2e8e129eb15c369813727ae
Pushed: local 98c93e3e28043e34f76f44fc34774b165c99962d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
