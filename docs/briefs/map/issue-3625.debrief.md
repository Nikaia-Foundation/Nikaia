1. **Most cost:** the drift in the logic package's lowered files. I had to work out that HEAD's binary also rewrites `sv_pre.rs` (one extra `lower-std` with `$NIKAIA_OLD`). Then pre-push went red on `lowered_digest_names_its_set` because I had left those files unstaged, so I had to run the 848 expectation tests a second time.
2. **Looked up:** where `?.` calls are checked (`check_core_a_safe_call` in `check_core_call_on.nika`) and emitted (`emit_core_safe_method` in `emit_core_places.nika`). I also looked up the existing `get_mut` path to copy (`mut_view_reads` in `check_core_stmt.nika` and `emit_core_flow.nika`). The brief could have named all three.
3. **Checks run:** the probe on both binaries, one build cycle plus the fixpoint check, the new test under `--both-settings`, the fails-before run, 156 related tests, and pre-push twice. Wasted: the first pre-push, and the issue's probe as written, which lacks `use std::collections` and `throws` and is refused before it shows the bug.
4. **One change:** builder.md should say that drift in the lowered files `lower-std` writes goes into the commit whole, because the digest covers every file under `lowered/`.
5. **What the issue lacked:**
   - `broke I5`: the probe does not compile as written (missing `use std::collections`, `collections::HashMap`, `fn main() throws`).
   - `rules-gap`: it did not say what a map not declared `mut` should give (I chose NK1139).
   - `knowledge: Lowering | a mutable view of a map entry is emitted through `mut_view_reads` and `index::get_mut(lend base, key)` (emit_core_flow.nika), and new forms reuse that.`
6. **Traps:**
   - `Fact: Core | lowered.rs's LOWERED_DIGEST covers every file under lowered/ (logic/ too), so pre-push's expectations step turns lowered_digest_names_its_set red unless all lowered drift from lower-std is staged with your change.`
   - `Fact: Core | HEAD's lowered set may not be at its fixpoint (2026-12-13, a266faab: logic/sv_pre.rs loses `.copied()` under HEAD's own binary); check with `$NIKAIA_OLD lower-std` before calling the drift yours.`
7. `Fact: none`
