Result: done
Gate: green
Tests: probe of #3967 prints `1` (before: `-1`); new grammar_a_bracket_after_a_built_in_is_an_element (.stdout) failed on the unfixed binary (NK1343 `mismatched types` for `a:string [ any ]`, and `-1` for the probe's rule) and passes --both-settings; tests/compiler --filter grammar 140 passed; test --std --filter grammar_ 21 passed; cargo fmt, clippy -D warnings clean; pre-push green (expectations 906)
Deviation: To build item 2 (a checker refusal of type arguments on a built-in) is not built: after the parser change no built-in but `dec` and the G_BUILTIN words reaches the checker with type arguments, so it would need a new NK code that was not reserved; a refusal of `count[T](p)`, `text[T](p)` and the like (still read as type arguments by `g_ref`'s G_BUILTIN branch) needs one more code from the supervisor
Found: 
Needs: 
Changelog: Grammar: after a built-in rule (`raw_ident`, `string`, `eof`, …) a `[` begins a bracket element, so `raw_ident [ raw_ident ]` reads `raw_ident` and then `[ raw_ident ]` instead of type arguments
Issue: meets I1-I13; the traced cause held (`g_ref`'s NAME branches read `generic_type_args` after any name)
Friction: none
Body: the parser (crates/nikaia/src/parser/mod.rs, Rust grammar block, #1020 exception, for #557 / #125) gets `G_PLAIN_BUILTIN`, the built-ins of Part II 10.8 that take neither patterns nor type arguments (`raw_ident`, `ident`, `string`, `char`, `any`, `digit`, `eof`, `here`, …), and two `g_ref` alternatives before the NAME ones that read such a name with no type arguments, so a `[` after it begins a bracket element; `dec[T](p)` and user rules keep their type arguments.
Files: crates/nikaia/src/parser/mod.rs tests/compiler/tests/grammar_a_bracket_after_a_built_in_is_an_element.nika tests/compiler/tests/grammar_a_bracket_after_a_built_in_is_an_element.stdout
Commit: In a grammar, a `[` after a built-in rule begins a bracket element
Fixes: #3967
Reviewed: 8a8408b623c4d97722f736007c83e23ec0f865e345f58c0c3416d2461fd9fd95
Pushed: local 979425f2ef41d7c7932185586d81ac429aee0914
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
