Result: done
Files: crates/nikaia-std/src/index.rs crates/nikaia-std/src/either_text.rs docs/generated-code.md tests/compiler/tests/a_text_key_of_each_kind_looks_up_a_map.nika tests/compiler/tests/a_text_key_of_each_kind_looks_up_a_map.stdout
Commit: A text key costs at opt-level 0 what its plain read costs: index::as_text reads through an inlined AsText
Body: The +8 Ir at opt-level 0 came from std's AsRef<str> impls, which stay calls at 0 (<&T as AsRef> then <str as AsRef>, EitherText's as_ref then Cow's deref), not from a type fact the emitter lacks (the same finding as #3771). index::as_text now takes T: AsText, a trait in index.rs with #[inline(always)] impls for str, String, block::Text, EitherText (a match on its Cow, in either_text.rs), Cow<str>, Box/Rc/Arc<str>, &T and &mut T; the emitter is unchanged and the #3808 decision to keep the helper holds. One-file callgrind kernel, rustc 1.100.1, overflow checks on, opt-level 0, Ir a lookup key (helper before / after / plain): String 10/10/9, &String 15/11/10, &str 10/7/2, owned EitherText 31/26/26, viewing EitherText 28/18/23; opt-level 3 the same for all (4). All 3 063 as_text sites in the lowered compiler type-check against the closed trait (cargo check nikaia-compiler, nikaia). The new test pins each key kind's lookup answer (lent item, cut view, mixed text, enumerate binding); it passes before the change too, since this is a cost fix with no output change.
Fixes: #3773
Tests: new a_text_key_of_each_kind_looks_up_a_map, mixed_text_key_lookup, a_key_from_enumerate_looks_up_a_map, filter_after_map_contains_key green --both-settings; cargo test -p nikaia-std --lib index:: ok; clippy -p nikaia-std clean; pre-push green (expectations 990)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Faster text-keyed map lookups at opt-level 0: a text key is read through an inlined trait, not std's AsRef calls (-4 instructions for a &String key, -3 for a &str, -5 to -10 for a mixed text)
Issue: broke I7: the Found named no cause and guessed a missing type fact; the cause was std's AsRef call chain at opt-level 0; broke I5: no probe or kernel was given for the 66 vs 58 figure, and the String key alone shows +1, not +8
Friction: none
Disk freed: none
Reviewed: 54bd2a76bd1ff151d5f0ea3bea13b8fa3a1b6d8d4e4159346d5d24bdc0e30c11
Pushed: local 9677bd4f48f771be83574b13e5c912cb59a8e81b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
