1. **Most cost:** almost none. Most of it went to checking that the commit the issue cites (3b5445b1, the read) and the commit for the write (162108842, under #3807) were both on `develop`. The binary was out of date, but `$NIKAIA_OLD` saved a rebuild.
2. **Looked up:** the commit that fixed the write, found with `git log --grep='index::set'`. The issue's own source, `docs/generated-code.md` rows 85–86 and 127, already marked the write "replaced (#3807)". Pointing the brief at that table would have answered the issue in one read.
3. **Checks:**
   - Ran `git show --stat` on both commits, read the existing test, and ran `a_list_write_is_rusts_own_index` with `--both-settings` on `$NIKAIA_OLD` (5 s, ok).
   - Ran the disk cleanup command.
   - Nothing was wasted.
4. **Change that would save the most:** before handing out a performance or "replace X" Found, the driver should grep the cited doc row for **replaced**, or `git log --grep` the helper's name. A stale issue would then be closed without a builder run.
5. **What the issue lacked:**
   - `broke I13`: the Found was filed with figures from before #3807 (67/74 Ir), after #3807's fix had already landed.
   - `broke I5`: the issue gives no probe snippet, only a pointer to `docs/generated-code.md`.
6. Fact: Probes | A cost Found that cites `docs/generated-code.md` is settled first by that table's *fate* column: a row marked **replaced** names the commit and the test that pins it.
7. Fact: Generated code | The emitter's indexed write is `emit_stmt.nika` `emit_stmt_assign_index` (list → `(BASE)[index::at(i)] = v`; a map key or a fixed array → `index::set`), pinned by `tests/compiler/tests/a_list_write_is_rusts_own_index.nika` (green 2026-12-21 at 0db1a5162).
   Fact: Generated code | `index::set` costs at opt-level 0 are 52 Ir per write on a `Vec` and 58 on a `List` (`docs/generated-code.md`, 2026-12-14, 162108842); I measured nothing myself.
