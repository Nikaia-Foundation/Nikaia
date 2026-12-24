Result: done
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered/check_core_ops.rs tests/compiler/tests/a_choice_of_literals_falls_back_beside_borrowed_text.nika tests/compiler/tests/a_choice_of_literals_falls_back_beside_borrowed_text.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: check: a `??` beside borrowed text takes an `if` or a `match` of literals as its fallback
Body: `m.get(k) ?? (if w { "i64" } else { "" })` drew NK1343 (rustc: type annotations needed): only a single literal was read as the view it is beside a map's or a list's text, a choice of literals was written with an open `.into()`. Met while fixing #4163, whose emit_expr change uses the form.
Part: #4163
Gate: green
Reviewed: 9d8ca59aabbbee1b13c4cdb683d6190ce1a415dcf3348db5e060973143889640
Pushed: local a0debbb600f47bd3542ee90e68c70a20097b1b9a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
