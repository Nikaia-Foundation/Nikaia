1. **Cost:** about seven build + `lower-std` cycles of 5-10 minutes each. Most went on needless keeps: my first rule gave about 30 compiler files a keep they did not need, and narrowing it took four rounds (`.clone()` of an element, loops that take their elements, `str` as a text view's name). The wide test filters (about 40 minutes) ran twice, because the first run found a regression of mine. The session was also cut off mid-build.
2. **Looked up:** Part I 6.6 and ADR-tether-v1 D9/D23, which decide the expected result; ADR-views-v5 D34; `lent_text_field`, `owner_roots` and `untethered_returns` in `buffers.nika`; `type_made` in `views.nika`.
3. **Checks:** probes, fixpoint, `tests/compiler` filters, 243 `it` tests, clippy, fmt, unproved and pre-push, all green at the end. Wasted: one `it` run whose summary my `grep`/`head` cut off, the overlapping filters (`view`, `keep`, `kept`, `list`), and two cycles where a six-line `nikaia lower` probe would have shown the fault.
4. **One change:** in `builder.md`, for a keep-rule change: after the first cycle, reduce each lowered file that gained `__keep` to a small program, and iterate with `nikaia lower` before building again.
5. **Issue** (judged from the rules as the brief quotes them; I did not open `docs/issues.md`):
   - `wrong I5`: it expects NK1104, but Part I 6.6 and ADR-tether-v1 D23 keep the local, so the program compiles.
   - `wrong I7`: `unkept_root` / `walked_part` are not the cause; `lent_text_field` in `buffers.nika` is.
   - `knowledge: Lowering and lower-std | A view of a local handed back is accepted by moving the local into the caller's keep, so an NK1343 "cannot return value referencing local variable" is first a missing origin in buffers.nika, not a missing refusal.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A text view's base name in a ledger type is "str", not "String", so a type test in buffers.nika that asks only a_viewed_buffer misses it.`
   - `Fact: Lowering and lower-std | A new origin in buffers.nika also needs clones_text to know the same place is text, or every .clone() of it takes a needless keep.`
   - `Fact: Core | nikaia test --bless failed for a new refusal test without a .stderr; after creating an empty one it filled it in.`
7. **Next builder, keeps:**
   - `Fact: Keeps and buffers | Start at lent_text_field, add_held_texts, owner_roots and decide_source in buffers.nika; nikaia lower F.nika and a grep for __keep shows the plan in seconds.`
   - `Fact: Keeps and buffers | Measure overreach with git diff of crates/nikaia-compiler/src/lowered/ for __keep: 6a48d3e983 (2026-12-27) adds none and removes one, in bounds_walk.rs.`
   - `Fact: Keeps and buffers | a_value_viewed_past_its_block_lives_in_the_keep_of_its_viewer caught the one regression of this run (2026-12-27); run it first after any change to for roots.`
