Result: done
Files: crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_expr.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_expr.rs tests/compiler/tests/access_hands_back_its_text_is_refused.nika tests/compiler/tests/access_hands_back_its_text_is_refused.stderr tests/compiler/tests/access_hands_back_its_view.nika tests/compiler/tests/access_hands_back_its_view.stdout
Commit: An access block that hands back its view of a number hands back the value
Body: The checker marks a door's parameter that an `access`/`access_all` block ends in (`door_copies`, check_core_args `door_views_handed_back`) when the held content copies (number, bool, char, tuple of them, open number); the emitter writes `*c`. A non-copy content (String, struct) draws NK1131 instead of a rustc error.
Fixes: #1454
Pushed: local a072f11add89e43bf4b38f9b46a31bf6072ef8f3
Tests: new access_hands_back_its_view (prints 4 / true / 5 6) and access_hands_back_its_text_is_refused (NK1131) pass --both-settings; both FAILED on the unfixed compiler with NK1343; --filter door (9), access (6), lock (37) green
Gate: green
Deviation: only block tails are walked: a `return c` inside an access block is not marked
Found: `let flag = SharedMut(true); let f = flag.access fn(b) { if b { b } else { false } }` draws NK1108 "this is a view of a `bool`" (also with `SharedMut[bool]`); a door's parameter over a value that copies should be the plain value (NK1257: a bool is copied at a read); suspected: the std contract of `SharedMut::access` types the parameter `ref T` and check_core_method does not unview it, check: type it plain and record `copied_item_params` as check_core_call_on's sort_by does
Needs: none
Changelog: An `access` or `access_all` block that ends in its view of a number, `bool` or `char` hands back the value, and one over a text or a struct is refused with NK1131, not with a rustc error.
Issue: meets I1-I13
Owner: none
Comment: none
Friction: the run was interrupted once by a timeout of the driver; nothing lost
Disk freed: none; cache 485M, disk 21G free of 252G, no new entry over 100 MB
Reviewed: 9c8db198e9f2d0dfa6883ce8311f798798322aa1824c958a2f4b01b58aec5599
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
