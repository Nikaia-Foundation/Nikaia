Result: done
Files: benches/map/reference.nika benches/map/README.md
Commit: benches/map: the reference table's control pointer is never null, the empty table points at a static group (ADR-pointers-v1 D17)
Body: Commit 1 ("A static run of bytes and a writing pointer") built raw::static_bytes and p.writing(). This commit moves the bench onto them. `end` is `raw::PointerMut[Slot[K, V]]` and is never null: empty_table() points it at `raw::static_bytes(0xFF, 17).writing().cast[Slot[K, V]]()` with mask 0 and growth_left 0. Every `self.end ?? return` is gone. A lookup on the empty table finds nothing; the first add finds its bucket EMPTY with no room and grows, so the group is never written. resize and drain test is_empty_singleton() (mask == 0) and never free the group; insert_grown leaves where growth had no memory. The slots are reached from the control address, as before. Same compiler, outputs byte-identical to std_map: knuc 164,346,106 -> 156,645,880 Ir (-4.7 %), churn 16,920,135 -> 16,457,159 (-2.7 %), brc 245,944,533 -> 236,971,830 (-3.6 %). --asserts: 180 of 180 points proved (182 of 182 before). --bounds: 15 of 21 indexes and 150 of 174 operations proved (150 of 175 before).
Fixes: #3708
Pushed: local fb7f9af7b2816a986e34d81e4819c30e79bd9d75
Tests: the three new tests pass with `nikaia test --both-settings --filter a_static_run` and failed on $NIKAIA_OLD (NK1171, raw has no static_bytes / Pointer has no writing). `--filter pointer` 22 passed and `--filter raw` 62 passed. clippy -D warnings clean, cargo fmt done, lower-std fixpoint held (the rebuild after the second lower-std was a no-op). pre-push green on both commits, expectations 845 tests. The three workloads' outputs are byte-identical to std_map's. --asserts and --bounds lose no proof.
Gate: green
Deviation: the empty group is static_bytes(0xFF, 17), not 16, because a one-bucket table cuts its control bytes as [0..<mask + 17], and a 17-byte cut of a 16-byte static would be out of bounds.
Deviation: writing() lowers to an identity call, not cast_mut, because raw::Pointer and raw::PointerMut are both NonNull<T> below (raw.rs), as reading() already does.
Deviation: a non-constant or zero n, and a non-constant or out-of-range b, are refused with the existing NK1305; the issue named no code, and I extended NK1305's Part III row to cover D17. This needs the supervisor's review.
Found: `unsafe { p[i] }` as a block's value warns of unused parentheses (rustc unused_parens on the emitted `(*(p).as_ptr().add(i as usize))`). Probe on $NIKAIA_OLD: `use std::raw` / `fn main() throws { let room = unsafe { raw::alloc[u8](4) } ?? return; unsafe { room.write(7) }; println(unsafe { room[0] }); unsafe { raw::free(room) } }` prints `warning: Unnecessary parentheses around block return value.` at `room[0]`, then 7. It should print no warning, since the program is correct. Suspected: emit_core_places.nika emit_core_raw_place always writes the outer parentheses that a following `.field` needs. Check: the read path at emit_core_reads.nika:1045 (deref) as a block tail.
Needs: none
Changelog: `raw::static_bytes(b, n)` lays down a static, read-only run of n bytes aligned to 16, and `p.writing()` makes a `raw::PointerMut` of a `raw::Pointer`, both inside `unsafe` (ADR-pointers-v1 D17); the map reference table's empty state allocates nothing and its pointer is never null.
Issue: wrong I5: the quoted figure "knuc 161.6 M against 195.8 M today" does not match HEAD, where the nullable table counts 164.3 M on this build (156.2 M in the README at f96eda6c); no code named for the refusals; the empty group of 16 bytes is one short of the [0..<mask + 17] cut
Comment: #3605 D17 is built (raw::static_bytes, p.writing()), and the map reference table's empty state now points at a static group: knuc -4.7 %, churn -2.7 %, brc -3.6 % Ir on the same build.
Friction: `nikaia test --bless` does not write a .stderr for a new test that has none, so I wrote it from `nikaia check` output with the path rewritten.
Disk freed: scratch bench builds removed; target/nikaia-project-tests 1.7G, / 35G free of 252G, no new cache entry over 100 MB
Reviewed: 94a71110870e3db277b060fb908186b3d6a1575ef5919092f83471ba8e0cfd19
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
