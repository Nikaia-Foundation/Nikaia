Result: done
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_collect.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_collect.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_text_literal_meets_a_bound_of_string.nika tests/compiler/tests/a_text_literal_meets_a_bound_of_string.stdout
Commit: A text literal handed to a type variable bounded by the program's own trait is a String
Body: A text literal at a type variable whose bounds include a trait the program declares and implements for `String` (not `str`), all of them met by `String`, is typed `String`, text of its own, and bound so: at a free function's argument (check_arguments `check_arguments_a_bound_wants_string`, the binding fixed in check_core_call via `check_arguments_owned_literals_bind`, since the bound read the pre-walk `str`) and at a struct literal's field (check_core_places, the struct's own bounds recorded in check_collect under the key `Name {}`). Emitted as `&String::from("four")` where the callee lends it, `String::from("four")` where kept. Not built: a list of text literals in a `Vec[K]` field, refused with NK1103 even with the type written out and without a bound, a separate defect.
Fixes: #3619
Tests: new tests/compiler/tests/a_text_literal_meets_a_bound_of_string (--both-settings) passes; fails on $NIKAIA_OLD (NK1164 three times plus NK1171); the issue's probe prints 4; tests/compiler filters bound (153), impl_ (22), generic (36), text_literal (16), literal (132) green; pre-push green including expectations (947 tests)
Gate: green
Deviation: none
Found: A list of text literals in a generic struct's `Vec[K]` field is refused even with the type written out, no bound involved: `struct W[K] { keys: Vec[K] }` / `fn main() throws { let m: W[String] = W { keys: ["four"] }; println(m.keys.len()) }` gives NK1103 "This value is a `W[String]` whose items are views, but the `let` declares a `W[String]` whose items are their own." (HEAD build 730388dfa + this change, and $NIKAIA_OLD) and should print 1, because a text literal is a `String` (Part I). Unannotated with `struct Keyed[K: Key]` it binds `K` to `str` and the method call draws NK1164. Suspected: check_core_places_a_declared_field binds `Vec[K]` from the list literal's `Vec[str]` before check_core_literal_by_use makes its elements owned; the check that settles it is whether `bind` there receives `Vec[str]`
Needs: none
Changelog: A text literal meets a bound of the program's own trait implemented for `String`: `h("four")` for `fn h[K: Key](k: K)`, and `One { key: "four" }` for `struct One[K: Key]`, no longer draw NK1164 (#3619).
Issue: complete
Owner: none
Comment: none
Friction: target/fast/nikaia fmt rewrote 157 unrelated lines of check_arguments.nika (continuation-condition bodies one indent shallower than the file has) though pre-push's fmt step is green on the file, so the edit was applied by script to HEAD's text instead of formatted
Disk freed: none (target/nikaia-project-tests 560M, 45G free, no new cache entry over 100 MB)
Reviewed: 68de8874cbee092a57209cfb1a2aa1ea639d66eeee7b0824db58750a883f6723
Pushed: local 3820146e7a60d78a81cb4aa783fb469d698b2196
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
