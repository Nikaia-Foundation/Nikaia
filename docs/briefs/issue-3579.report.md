Result: done
Gate: green
Tests: new tests/compiler/tests/a_kind_arm_returned_as_an_option_is_wrapped_in_some.nika (.stdout `3 -1`, `5 -1`, `2 -1`: the issue's probe, an `I64` arm returned as `i64?`, and the arm bound by a `let` then returned), --both-settings ok; on the binary before the change (404e557df) the probe drew NK1343 (rustc: expected `Option<&[u8]>`, found `&[u8]`); --filter kind 42 ok, option 111 ok, match 97 ok, bytes 69 ok, return 84 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings clean
Deviation: none
Found: a kind arm handing back the narrowed text is refused at the result NK1261 asks for: `fn text[K](key: ref K) -> String? sync { return match K::kind { Text => key, else => null } }` with `fn main() throws { println(f"{text("ab") ?? "-"} {text(1) ?? "-"}") }` (the match arms on lines of their own) gives NK1104 "You're returning a view of a `String`, but the function is declared to return a `String` of its own"; written `-> ref String?` it prints `ab -` but warns NK1261 "`ref` is redundant here: a result written `ref String?` says what `String?` already says", so the two messages contradict; the non-generic `fn t(key: ref String, c: bool) -> String? sync { return if c { key } else { null } }` runs (`ab`); should run as `-> String?` as the non-generic form does (ADR-text-representation-v2 D2: the result is a view where it points into a parameter); cause unknown, suspected the result-view inference not counting a kind-narrowed read of a `ref K` parameter as a view of it
Needs: none
Changelog: A kind arm handed back where the result is an option (`Bytes => key, else => null` into `ref Bytes?`) is wrapped in `Some` (was NK1343)
Issue: fits I1-I13; I7 confirmed: the kind_narrowed branch of EmitState::emit_expr (emit_expr.nika) returned before emit_expr_unmixed's `some_tails`/`wrapped` wrap
Friction: none
Body: emit_expr.nika: the kind_narrowed branch of emit_expr writes the wrap its slot asks for around the kind primitive (`wrapped` first, then `Some(` of `some_tails`), as the narrowed-read branch above it does. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_expr.rs tests/compiler/tests/a_kind_arm_returned_as_an_option_is_wrapped_in_some.nika tests/compiler/tests/a_kind_arm_returned_as_an_option_is_wrapped_in_some.stdout
Commit: A kind arm returned as an option is wrapped in Some
Fixes: #3579
Reviewed: 1e7910e7a66b1d39c7c06ee0bff65ba52e6870c3612925816d0e720ca21295bb
Pushed: local a35b2b86ab6e209371e2c4674da853aee385cd02
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
