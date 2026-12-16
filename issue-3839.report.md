Result: done
Gate: green
Tests: grammar_action_interns_built_text (a::b, true, false, ab) and intern_outside_an_action_refused (NK1117) pass --both-settings; --filter grammar 133 passed --both-settings; the probe drew NK1117 at each action intern on the unfixed binary (and NK1109 for words: on an entry interning only in its action); clippy clean; lower-std fixpoint holds
Deviation: none
Found: none
Needs: none
Issue: met I1-I13; the three tests went into two programs (equality inside the built-text test)
Friction: nikaia fmt of the HEAD binary and the fresh one re-indents a continued `if` body on every compiler .nika file it touches (1237 lines in emit_core_calls.nika), so the changed files were left unformatted to keep the commit to its own hunks
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/ledger_items.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/grammar_action_interns_built_text.nika tests/compiler/tests/grammar_action_interns_built_text.stdout tests/compiler/tests/intern_outside_an_action_refused.nika tests/compiler/tests/intern_outside_an_action_refused.stderr
Commit: A grammar action interns text it built with intern(s) (ADR-grammar-syntax-v1 D22)
Body: In a grammar's action `intern(s)`, s a String or a view of one, is a call giving winnow_grammar::Symbol (checker, fact action_interns), lowered to `_state.intern(..)` on the context table the element intern(p) uses; an entry whose actions intern takes words: as one using intern(p) does (ledger grammar_entry_interns). Outside an action, or where the program declares its own intern, nothing changes (NK1117).
Changelog: A grammar action can intern text it built: `intern(f"{a}::{b}")` gives the same `Symbol` as `intern(p)` for an equal spelling (ADR-grammar-syntax-v1 D22).
Fixes: #3839
Reviewed: 273f887f732123c16a77ef742f3680423c493ea7ebbf40f005d569a536b28895
Pushed: local 29c3aa1ad8e3d8c187df02ee106923cca446b7cc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
