1. **Cost:** waiting took the most time: about 9 minutes per wide test filter (`view`, `text`, `field`, `list`), and five compiler builds. Two builds were avoidable. `part_read_in_place` returned early before my new check, and the f-string fix first covered only `let`, not an assignment read after its block.
2. **Looked up:** how text tiers decide a view (`views_a_temporary`, `unkept_root`, `element_kinds`, `part_read_in_place`), ADR-tether-v1 D24 for text made in a call, and how to build HEAD plus my hunks while `text_tiers.nika` held edits of two ended runs.
3. **Checks:** probes on old and new binary, 15 wide filter runs, packages yaml, json and http, clippy, warnings, the `lower-std` fixpoint, and pre-push twice (not before the second code commit). Wasted: the second `text` run was mostly a repeat, and running pre-push beside the tests may have caused two "settings disagree" failures, which passed alone.
4. **One change:** the driver should set aside or name the uncommitted edits of ended runs before it starts an issue; they forced the separate copy, its lowering and a final rebuild of the main tree.
5. **Issue lacked:**
   - `rules-gap`: the probe had one shape; the neighbours (`Vec()` against `[]`, a lent container, `?? "-"`) had two further causes.
   - `knowledge: Lowering and lower-std | An empty container made by a call (`BTreeMap()`, `Vec()`) and one begun with `[]` took different paths in the text tiers until cbf13fcb.`
   - The cause was marked unknown, which the rules allow.
6. **Traps:**
   - `Fact: Lowering and lower-std | A compiler built from a copy of the repository with the shared CARGO_TARGET_DIR keeps that copy as its sysroot, so rebuild target/fast from the main tree before deleting the copy.`
   - `Fact: Probes | Run a view or text defect with the container begun as `[]` and as `Vec()` or `BTreeMap()`, owned and lent, and with the field shorthand, since each took its own path.`
   - `Fact: Core | Do not run pre-push beside a `nikaia test --both-settings` run on the same cache: two tests said "the settings disagree" then and passed alone (suspected cause, 2026-12-26).`
7. **Same work area:**
   - `Fact: Text tiers | An NK1106 or NK1104 on a view starts in text_tiers.nika at views_a_temporary, unkept_root, element_kinds and part_read_in_place (2026-12-26, cbf13fcb).`
   - `Fact: Text tiers | Text held for a statement needs both held_receivers in buffers.nika and emit_core_hold_chain_base in emit_core_reads.nika (2026-12-26, 2d21d99c).`
   - `Fact: Text tiers | nikaia test --both-settings --project tests/compiler --filter view runs 546 tests in about 9 minutes (2026-12-26, run of #4608).`
