1. **What cost the most.** Finding where a hull gets its type. The issue pointed me at `check_crossings_a_call_that_hands_its_number_back`. The real path is different: `CheckState::hull` types the hull, `check_core_stmt` tracks the `let`'s open element, and `open_list_of` reads it. I traced that path by hand before writing any code. The rustc failure on the `Shared` index cost a second round: the test had to be changed and that defect separated out as its own Found.
2. **What I looked up.** ADR-285 D1/D34 (open numbers), `is_hull` in sharing.nika, how `state.flow.open_elements` and `open_literal_lists` work, and where NK1245 is raised (`a_value_of_no_known_type`, check_arith.nika).
3. **Checks.**
   - Ran:
     - the four issue probes on HEAD
     - neighbouring shapes
     - one fix cycle and the `lower-std` fixpoint
     - the new test with `--both-settings`, and on `$NIKAIA_OLD`
     - the open_number, seen, lock and shared test filters
     - `drive_merge_shared_checkout` on the old binary (it fails there too)
     - cargo fmt, clippy, pre-push
   - Wasted: the clippy run, since only lowered files changed. Also the shared filter, which drew in a driver-script test that is already red on develop.
4. **One change that would save the most.** Add a facts line saying how a hull is typed (`CheckState::hull` → `Named{handle,[held]}`) and that open elements are only tracked on `let`s.
5. **What the issue lacked.**
   - `wrong I7`: the suspected function only covers a bare `Ty::Var` result, and hulls never reach it.
   - `knowledge: Core | A literal walked in place without a let annotation must go into open_literal_lists, or its elements stay unsuffixed.`
   - `rules-gap`: the issue's `Shared([5,6]); n[1]` probe mixed two defects (the checker's NK1245 and an emitter NK1343). No rule asks that each probe be checked through to rustc.
6. **Traps for the next builder.**
   - `Fact: Core | A hull (Shared/SharedMut/Locked) is typed by CheckState::hull, not by a contract, so contract-based number rules never see it.`
   - `Fact: Core | tests/compiler filter "shared" includes drive_merge_shared_checkout, which is red on develop (dd6d1e5ea, 2026-11-29).`
7. `Fact: none` (no topic section named or worked in).
