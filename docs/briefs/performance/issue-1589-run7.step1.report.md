Result: partial
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/emit_expr.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/emit_expr.rs crates/nikaia-std/src/index.rs crates/unsafe/task-block/src/text.rs tests/compiler/tests/a_given_cut_is_shrunk_where_it_leaves.nika tests/compiler/tests/a_given_cut_is_shrunk_where_it_leaves.stdout
Commit: A given cut is shrunk where its text leaves the function, not where it is cut
Body: ADR-text-reuse-1 D2: a name a giving cut's let made (facts.given_names) is wrapped in index::shrunk at a use where it leaves (return, tail value, push argument, field store; facts.shrunk_leaves, check_function_shrunk_leaves); shrunk keeps the buffer unless the text is under half its capacity; a local is not shrunk. Rust added: index::shrunk, task-block Text::shrink_to_fit. Measured 10^5 lines of 207 bytes keeping a 6-byte tail: peak heap 44.6 MB -> 6.8 MB, allocs 300,061 -> 400,062, Ir 693 M -> 836 M.
Part: #1589
Changelog: A text cut from a longer one and returned, pushed or stored gives back the unused part of its buffer when it keeps under half of it
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 97b458bc08cf0f5921fbcd4b0176b155dd63988ad06c60d6b65f2f6880aad504
Pushed: local 8f00163152ab9215f94567aef8886a3fbcceaee6
