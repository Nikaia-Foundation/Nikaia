1. **Most time:** waiting. The two test/clippy runs took about 5 and 12 minutes, one pre-push went past the 10-minute foreground limit, and the two build cycles added more. The design work was finding every place that looks only in the caller's file (check, slots, brackets, kinds). I can't rank the early turns exactly, because my context was compacted.
2. **Looked up:** where copies are recorded and written (`check_program_instantiations_beside`, `facts.unrolled`, `facts.field_copies`, `emit_slot_of`), and ADR-type-kinds-v1 D1/D9/D11, ADR-304 D6/D7 and ADR-333 D3.
3. **Checks:** `test --known`, 11 filters in both settings, `it` (reflection, `units::check`), clippy, fmt, fixpoint, pre-push, and probes on the old and new binaries. Partly wasted: the wide filters `kind` and `copies` ran twice, and so did pre-push for the second commit, over an NK1111 warning in my own test. The first pre-push printed nothing and I did not capture its exit code, so I committed step 2 on an unconfirmed green; the later pre-push exited 0.
4. **One change:** have builder.md say to run pre-push in the background with its exit code printed, and to run it on a new test before the long test run.
5. **Issue lacked:**
   - `rules-gap`: the sibling forms that fail for the same reason (walks, brackets, `f.ty::kind`, a chain over three files); no rule I know of asks for them, but I did not re-read `docs/issues.md` to confirm.
   - `knowledge: Lowering | A copy of a generic, walk or field function is written by the file that declares it, so its checker must gather the calls from every file in world.beside.`
6. Traps:
   - `Fact: Core | nikaia run scripts/pre-push.nika can take over 10 minutes when compiler sources are staged, so run it in the background and print its exit code.`
   - `Fact: Core | In a test that writes a program as a string, {p.a} draws NK1111 when p is also a local of the test, so give the embedded program other names.`
   - `Fact: Core | catch as name { ... } does not parse; write catch { ... } and read error inside it.`
7. Same work area:
   - `Fact: Reflection copies | Start in check_program.nika (check_program_instantiations_beside, check_program_calls_between), check_core_call.nika (check_core_call_filled) and emit_core_args.nika (copy_here).`
   - `Fact: Reflection copies | A comptime value parameter called from another file still draws NK1343 (2026-12-24, 6664c3b5ca).`
