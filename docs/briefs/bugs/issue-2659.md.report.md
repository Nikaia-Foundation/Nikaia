Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/text_tiers.nika tests/compiler/tests/a_struct_of_views_thrown_into_a_typed_channel_owns_its_text.nika tests/compiler/tests/a_thrown_struct_of_views_owns_its_text_in_the_box.nika tests/compiler/tests/a_thrown_struct_stores_no_view_of_a_lent_value.nika tests/compiler/tests/a_thrown_struct_stores_no_view_of_a_lent_value.stderr
Commit: A thrown struct's text is its own: a view of a lent value stored in it is refused in the checker, not by rustc (#2659)
Body: Cause traced: the text-tier pass (text_tiers.nika) made `Error.text` a view or mixed field because a view went into it, so the checker read the field as a view and let `text: n.raw` through, and rustc then refused the thrown `Error<'_>` (NK1343). The fix: `declared_of` records each struct the program implements `Error` for (`thrown_structs`), and `a_keep_position` pins those structs' fields as text of their own, as a `keep` parameter is pinned. The issue's probe (`Node.raw` a view) now draws NK1106 "`Error.text` holds a `String` of its own, but you're giving it a view" with the help `.clone()`; it drew NK1343 "lifetime may not live long enough" before. The owned-`Node.raw` variant also drew NK1343 ("cannot return value referencing local variable `n`"), not the NK2106 the Found claimed; it is refused now too. The two tests of thrown structs of views (#3731, #3478) live in files that write `keep`, so with the field owned, D2 asks for `keep message` on `fail`, `Stream::error`, `reject` and `error_of` (NK2302); they now say so and print the same output. packages/yaml keeps `text: n.raw.clone()`.
Fixes: #2659
Tests: new tests/compiler/tests/a_thrown_struct_stores_no_view_of_a_lent_value (.stderr, two NK1106) fails on $NIKAIA_OLD (NK1343 twice); `nikaia test --both-settings --filter thrown` 5 passed; checked db, json, parser-generator and yaml files that implement Error: same findings as $NIKAIA_OLD; lower-std fixpoint stable (only text_tiers.rs, lowered.rs moved); pre-push green, expectations green (984 tests)
Gate: green
Deviation: the decision named NK2106 at `text: n.raw`; the probe's shape (the lent value's text a view) draws NK1106, the checker's existing code for a view stored in an owned `String` field, with the same `.clone()` help; the owned-text shape draws NK2106 where the lent text is not a view
Found: none
Needs: none
Changelog: A struct thrown as an error owns its text: storing a view of a borrowed value in one is refused with a `.clone()` help (NK1106/NK2106) instead of an internal compiler error, and its constructor's `String` parameters are kept (`keep`, ADR-views-v5 D2, in files that write `keep`).
Issue: wrong I7: the Found claimed the owned-text variant gives NK2106; on a21c9e229 it gave NK1343 too
Comment: none
Friction: `nikaia fmt` on text_tiers.nika reformats the whole file (the pre-#2976 head shape), so the edit had to be redone on HEAD's copy
Disk freed: none (cache 1.8G, 23G free, no new entry over 100 MB)
Reviewed: 89cee03930cd2eca667a635bf80d5af6696d13532d219d749965f1df6b0f56cf
Pushed: local 19ab0785e917108e3998540e2325ba4adc2ead77
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
