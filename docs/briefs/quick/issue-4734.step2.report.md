Result: done
Commit: `cloned()` over a lent list of `T?` hands owned values
Body: a walk of a lent `Vec[T?]` hands `&Option<T>` below, but `check_core_method_cloned` took a `T?` element, whose type says no view, as owned and left `cloned()` out, so the chain ended in NK1343. A tuple has the same case since #1303.
Part: #4734
Files: crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_method.rs tests/compiler/tests/a_cloned_walk_of_a_lent_list_of_options_hands_them_owned.nika tests/compiler/tests/a_cloned_walk_of_a_lent_list_of_options_hands_them_owned.stdout
Tests: nikaia test --both-settings --filter cloned 14, option 122, collect 40, all ok; the before binary refuses the test (NK1343 at all five functions once its tail collect is a return); clippy and pre-push green
Gate: green
Changelog: `cloned()` over a list of optional values. `xs.iter().cloned().collect()` over a lent `Vec[i64?]` or `Vec[String?]` builds; it ended in an internal compiler error, NK1343 (ADR-collections-v4 D11, #4734).
Reviewed: d7c42704d30a056d2091b2e30a02d888dedabb04c3609e99116ed1617691b833
Pushed: local a6a4ba7886062524ed779642cf11883fb0d7203f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
