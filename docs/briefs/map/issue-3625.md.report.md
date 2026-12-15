Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_places.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_places.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_pre.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_smtlib.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_mut_method_through_optional_chaining_changes_the_entry.nika tests/compiler/tests/a_mut_method_through_optional_chaining_changes_the_entry.stderr tests/compiler/tests/a_mut_method_through_optional_chaining_changes_the_entry.stdout
Commit: A mut method called through ?. on a map entry changes the entry in place
Body: The checker records `m[k]?.m(…)` whose own-type method changes its receiver (new fact `mut_reaches`, with the lend `&mut ` or nothing for a `mut` parameter, as `mut_view_reads`) and refuses it with NK1139 where the map is not `mut`; the emitter reads such an entry with `nikaia_std::index::get_mut` instead of `*index::get`. Works through a local, a `mut self` field and a `mut` parameter. The commit also carries the logic package's lowered `sv_pre.rs`/`sv_smtlib.rs`/`lowered.rs` and `nikaia.proofs`, which HEAD's own binary (`$NIKAIA_OLD lower-std`) rewrites the same way: HEAD's lowered set was not at its fixpoint after "Copyable parts of a ref match are copied out…", and the lowered digest covers those files.
Fixes: #3625
Pushed: local 534dc581e5f1dea0ec74902e9818e742936603de
Tests: new a_mut_method_through_optional_chaining_changes_the_entry (stdout 2/false/3/8, empty stderr) ok under --both-settings, FAILED on $NIKAIA_OLD (NK1343 cannot borrow `*__nikaia_it` as mutable); filters optional/safe/entry/reach/chain 156 passed; lower-std fixpoint held; pre-push green (expectations 848 green)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `mut self` method called through `?.` on a map entry (`m[k]?.add(1)`) changes the entry in place; on a map not declared `mut` it is refused with NK1139.
Issue: complete
Friction: pre-push's expectations step went red on lowered_digest_names_its_set because HEAD's logic-package lowered files drift under lower-std and I had left them unstaged; it passed on the working tree, which cost a second 848-test run.
Disk freed: none (target/nikaia-project-tests 2.5G, / 33G free; new entry over 100 MB: rust-library-user/af99f455… 888 MB)
Reviewed: b4a09581a3daa8e77951e0fe513f2374762758eb61fd50a25e6de45eaceedc15
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
