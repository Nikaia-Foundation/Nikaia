Result: done
Files: crates/nikaia-std/src/compiler/views.nika crates/nikaia-std/src/compiler/lowered/views.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_text_grown_by_plus_equals_holds_no_view_of_what_it_appends.nika tests/compiler/tests/a_text_grown_by_plus_equals_holds_no_view_of_what_it_appends.stdout
Commit: Text grown by += holds no view of what it appends
Body: views.nika rsrc_block bound a local assigned with an operator (s += w) to the reach of w as a plain assignment does, so a view of an owned f-string grown by += and handed back drew NK2302 "hands back a view of w, which it takes by value". A compound assignment copies (text) or computes a number, so it puts no view into the local; only a plain assignment rebinds now. Found while building the fix for #3632; the test failed with that NK2302 before.
Part: #3632
Changelog: Fixed: text grown with += and then handed back as a view is no longer refused as a view of what was appended (NK2302).
Reviewed: f2828ffe6c051dbfe28d9dd03176220f14251d3a93bc00cd9e0a22121cbdf741
Pushed: local 3475fac1d2bdef893f2b56b333f697ed8837e29c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
