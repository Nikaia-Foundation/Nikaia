Result: done
Pushed: local 375d5407db770b3974a51cf298facde04aed2955
Gate: green
Tests: probe of #3854 prints `ab` for `[ s:text(raw_ident) ]` on `[ab]` and for `paren( s:text(raw_ident) )` on `(ab)` (before: `Didn't expect [` and NK1117); new tests grammar_a_bracket_in_the_input_binds_the_labels_inside and grammar_paren_binds_the_labels_inside pass --both-settings (the same shapes failed on the unfixed binary: parse refusal, NK1117, NK1343 for `x:paren(..)`); tests/compiler --filter grammar 137 passed; test --std --filter grammar_ 21 passed; lower-std fixpoint; cargo fmt, clippy -D warnings clean; parser:: unit tests ok
Deviation: none
Found: `a:raw_ident [ b:raw_ident ]` binds both, but `raw_ident [ raw_ident ]` (a name, then a bracket around a name) is read as the name with type arguments (`generic_type_args`, crates/nikaia/src/parser/mod.rs `g_ref`, traced): `grammar G { rule WS = " "* -> { } entry rule f -> i64 = n:count(raw_ident [ raw_ident ]) eof -> { n } }` with `println(G::f("x [y]") catch { -1 })` prints `-1`, Part II 10.8 reads it as `raw_ident` then `[ raw_ident ]` and should print `1`; no decision yet whether a name's `[T]` needs no space before it or a bracket element after a name must be grouped, and the checker accepts the built-in `raw_ident` with type arguments without a word
Found: a label on a group of a sequence draws an internal error: `grammar G { rule WS = " "* -> { } entry rule e -> String = x:( "[" s:text(raw_ident) "]" ) eof -> { s.clone() + x } }` with `println(G::e("[ab]") catch { "fail" })` gives NK1343 `cannot find value x in this scope`; Part II 10.8 says `( p )` yields as `p` and `p q` yields each binding, so either the checker refuses the label with an NK code or it binds a value; no decision yet which; cause suspected in emit_pattern.nika `emit_pattern_body`'s `Pattern::Bind` over a grouped `Seq` (the checker's `pattern_type` accepts it)
Needs: 
Changelog: Grammar: `[ p ]` matches the input's bracket around `p` and `paren( p )` binds the labels inside it, as Part II 10.8 lists; `x:[ p ]` and `x:paren( p )` bind what `p` yields
Issue: meets I1-I13; its suspected cause (no bracket alternative in `g_atom`) held, and `paren` was a built-in passed through to winnow-grammar whose labels the checker kept nested
Friction: none
Body: the parser (crates/nikaia/src/parser/mod.rs, Rust grammar block, #1020 exception) gets `g_delimited` for `[ p ]` and `paren( p )` in `g_atom`, and a `g_bind` alternative for `x:[ p ]`; tree_build.nika's new `delimited_pattern` builds the group `( "[" p "]" )`, so labels inside are the action's as a sequence's are, a label on the whole binds `p` (`"[" x:p "]"`), and a choice inside keeps its own group. `paren(a, b)` with two arguments still reaches the old built-in path. No change in winnow-grammar.
Files: crates/nikaia/src/parser/mod.rs crates/nikaia-compiler/src/tree_build.nika crates/nikaia-compiler/src/lowered/tree_build.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/grammar_a_bracket_in_the_input_binds_the_labels_inside.nika tests/compiler/tests/grammar_a_bracket_in_the_input_binds_the_labels_inside.stdout tests/compiler/tests/grammar_paren_binds_the_labels_inside.nika tests/compiler/tests/grammar_paren_binds_the_labels_inside.stdout
Commit: The grammar front end reads `[ p ]` and binds the labels inside `[ p ]` and `paren( p )`
Fixes: #3854
Reviewed: 2e2e9ab42940efbade1aff8e9c3ec239fdfddfcdad19aecd72d0868fddd3ea5d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
