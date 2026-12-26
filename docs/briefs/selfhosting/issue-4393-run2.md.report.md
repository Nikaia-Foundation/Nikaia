Result: done
Files: crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_lent_copy_handed_on_beside_a_value_of_its_own_is_copied_out.nika tests/compiler/tests/known/a_lent_copy_handed_on_beside_a_value_of_its_own_is_copied_out.stdout tests/compiler/tests/a_lent_copy_handed_on_beside_a_value_of_its_own_is_copied_out.nika tests/compiler/tests/a_lent_copy_handed_on_beside_a_value_of_its_own_is_copied_out.stdout
Commit: fix: a lent copy handed on by an arm beside a value of its own is copied out
Body: Traced, the cause the first run found: a read-only parameter of a package copy type is lent (`&Tail` below), but the checker types it as `Tail`. An `if`/`match` arm that hands it on beside `Tail::Statement` was written as a bare `tail`, so rustc refused it (NK1343 "`if` and `else` have incompatible types"). The fix: CheckFlow.lent_copy_reads records each read of such a parameter (the Variable arm in check_core_expr, `a_package_copy` + `a_side_is_lent`). After each `if`/`match` is checked, check_core_flow_copied_lent_arms walks `value_leaves`. When some other leaf is a value (not null, not a lent name or lent value read, its `arm_type_of` neither a view nor unknown), it puts the lent leaves into facts.copied_views, and the emitter writes `*tail` (ADR-294 D9.1, ADR-387 D1). When every leaf is lent (`if a { tail } else { other }`), the choice stays a view. This walk drew NK2105 in the first run because of a keeps defect; that was fixed by #4476 (10d18d0ac). Probe: the known test, which had 6 NK1343 sites on HEAD's binary (743ecdb46); it now prints the expected value/statement lines, and `nikaia test --known` moved it into tests/.
Fixes: #4393
Tests: known defect a_lent_copy_handed_on_beside_a_value_of_its_own_is_copied_out fails on $NIKAIA_OLD (743ecdb46, 6x NK1343) and passes after the fix at --both-settings, moved by --known; lower-std fixpoint stable (lowered.rs digest unchanged over a second build and lower-std); clippy -p nikaia-compiler clean; tests/compiler --filter cop 114 passed, --filter arm 98 passed; pre-push green (expectations green, 977 tests; warnings at the census)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A read-only parameter of a type that copies, handed on by an `if` or `match` arm beside a value of its own, is copied out instead of failing as an internal compiler error (NK1343) (#4393).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 3.4G, / 34G free; no new cache entry over 100 MB)
Reviewed: 70a44b792bb61d3652beb78c81ec78c3aac219d4cbdcfbb366039837e0392083
Pushed: local 05a11380ce1f8c35808438d2a221a02fd446956a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
