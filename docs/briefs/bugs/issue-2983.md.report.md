Result: done
Files: crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs tests/compiler/tests/a_collect_of_static_text_items_is_static_text.nika tests/compiler/tests/a_collect_of_static_text_items_is_static_text.stdout
Commit: A collect of static text items is static text again
Body: The issue's probe still failed on develop 9219188c7: `let ps: Vec[String] = ["a", "b"]; let m: collections::HashSet[String] = ps.iter().collect()` gave NK1343 "`ps` does not live long enough" (and `return ss.iter().collect()` gave "cannot return value referencing local variable `ss`"). Cause, traced: the tier pass gives the target the same type as the source, `&'static str` items (ADR-text-representation-v2 D29), which is right; the emitter's text-slot collect (emit_core_calls.nika, the `text_slot_collects` branches of the adapter `.map` and of the loop's push) wrote `AsRef::<str>::as_ref(item)`, which reborrows a `&&'static str` for only as long as the list lives. Fix: those two places now go through an inline `__NikaiaSlotText` trait (the `__NikaiaKeep` pattern, no new std Rust) that gives `&'a str` from `&&'a str`, `&'a str`, `&'a String`, `&&'a String` and `&'a EitherText`, so static text stays `'static` and a view of a `String` slot is the same as before. No lowered tool file uses the path, so only the emitter's own lowered file changed. After the fix the probe prints 2.
Fixes: #2983
Tests: new tests/compiler/tests/a_collect_of_static_text_items_is_static_text (list, HashSet, filter, handed back from a fn, struct field) failed on $NIKAIA_OLD with five NK1343 and passes on both settings now; a_collect_of_text_views_from_string_slots_builds, an_element_view_of_a_text_list_is_the_one_text_view, a_chain_over_a_list_is_one_loop green on --both-settings; lower-std fixpoint stable (second build, same lowered diff); clippy -D warnings, cargo fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `Vec[String]` of literals collected with `iter().collect()` into a list or set, or handed back from a function, no longer stops with NK1343 "does not live long enough"; its items stay static text.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 2.4G kept, 11G free; no new entry over 100 MB)
Reviewed: 259d219fcc143ea1a23036fc7c9803eed6b752d76b0e86bfa6f98a1755606f21
Pushed: local d92157c8c54a54df37425254e72cfc33e8e4ab56
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
