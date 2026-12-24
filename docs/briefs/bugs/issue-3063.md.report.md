Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/type_rules.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/type_rules.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/an_element_taken_from_a_list_by_index_holds_its_rules.nika tests/compiler/tests/an_element_taken_from_a_list_by_index_holds_its_rules.stdout
Commit: An element taken from a list by index or by first/last/get ?? holds its type's rules (ADR-369 D3)
Body: Probe `let u = all[0]; assert(u.len <= u.name.len())` of `struct Slot { len: i64, name: Vec[i64], assert(len >= 0 && len <= name.len()) }` gave NK1300 "`u` is not a whole number the prover reads" on HEAD 5dcf82c6c; ADR-369 D3 says the rule holds for "an element taken from a list". Two causes, traced: (1) type_rules.nika tr_given_elements gave the rules only to a `for` binding: now a one-name immutable `let` of `list[i]`, or of `list.first()/last()/get(i)` whose `??` returns, breaks or continues (new tr_taken), gets them given after the `let`; (2) adding only (1) left the claim unreadable: the checker records a `let`'s type for the prover's field paths only for a call (check_core_stmt.nika `fields`), and prover_walk.nika gave field names only to Call/MethodCall values; both now take Index and Coalesce too (check_core_stmt_an_element). Still refused, unchanged: `let u = w` of a struct local (no element taken).
Fixes: #3063
Tests: new an_element_taken_from_a_list_by_index_holds_its_rules failed on $NIKAIA_OLD (5x NK1300), passes --both-settings; --filter rule 52/52 both settings; --filter element default setting 108/108, --both-settings 7 "settings disagree" only on rustc/sync-note stderr, each of the 7 passes alone --both-settings (cache eviction at NIKAIA_CACHE_LIMIT=2G mid-batch, 2.7G cache); lower-std fixpoint stable; clippy clean; pre-push adr-refs red on others' files (ADR-views-v4 D37 in view_changes.nika and a_list_keeping_a_lent_field_views_its_source.nika), rest green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An element taken from a list by index, or by `first`, `last` or `get` whose `??` leaves, holds its type's rules where it is read (ADR-369 D3)
Issue: wrong I7: tr_given_in_stmt's missing arm was half the cause; the prover also lacked the element's field paths (check_core_stmt.nika `fields`, prover_walk.nika let match)
Owner: none
Comment: none
Friction: `nikaia test --both-settings --filter element` (108 programs) reports 7 "settings disagree" whose only difference is rustc warnings printed by the setting that rebuilt an entry the 2G cache limit had evicted; the same programs pass alone
Disk freed: none (target/nikaia-project-tests 2.7G kept, 4.2G free, no new entry over 100 MB)
Reviewed: e69b88b0bdc008d6c97be7d55e5abf1d8755fa6f9aa3da1a0ccedc91a53ec370
Pushed: local 94ed97e668b6de6d80c11dd8cb9b646f9faee7c5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
