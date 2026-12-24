Result: done
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs tests/compiler/tests/collect_pairs_into_map.nika tests/compiler/tests/collect_pairs_into_map.stdout
Commit: A collect of the tuples a walk lends copies each out: pairs from iter() build a map, a set or a list
Body: The lowering clones, the checker refuses nothing (choice by ADR-384 D2 and ADR-231 D1: a walk's tuple is lent below as &(A, B), which no FromIterator takes, and a copy of a tuple of numbers or text views costs nothing). New checker fact tuple_collects (check_facts.nika), set in check_core_method.nika for a Seq::collect whose receiver is in lent_walks and whose item is a tuple, unless the receiver is already a cloned()/copied() step; emit_core_calls.nika writes .cloned() after that receiver, beside copied_walks' .copied(). The fix covers HashMap, BTreeMap, HashSet and Vec targets, of i64 and of text pairs.
Fixes: #2601
Tests: collect_pairs_into_map.nika (new, --both-settings) passes, and failed with NK1343 on $NIKAIA_OLD (HashMap<&str, &str> from &(&str, &str)); 124 tests/compiler programs matching collect|cloned|tuple|chain|a_set_is_walked|entry_or_default pass with --both-settings; lower-std fixpoint clean; cargo fmt --all; pre-push green
Gate: green
Deviation: none
Found: `use std::collections` / `fn main() throws { let ps: Vec[(String, String)] = [("a", "1"), ("b", "2")]; let m: collections::HashMap[String, String] = ps.iter().cloned().collect(); println(f"{m.len()}") }` gives NK1343 "Rustc output: a value of type `HashMap<Text, Text>` cannot be built from an iterator over elements of type `(&str, &str)`" on HEAD's build with this fix, and on $NIKAIA_OLD; it should print 2 (Part I 4.5, collect into a map; ADR-384 D2 Seq::cloned); suspected: the text-tier pass (text_tiers.nika) makes the list's pairs (&str, &str) and leaves the map's String owned when the chain carries .cloned(); settled by lowering the probe and reading the two types
Found: `use std::collections` / `fn main() throws { let ps: Vec[String] = ["a", "b"]; let m: collections::HashSet[String] = ps.iter().collect(); println(f"{m.len()}") }` gives NK1343 "Rustc output: `ps` does not live long enough" on HEAD's build with this fix and on $NIKAIA_OLD (also `let t: Vec[String] = ss.iter().collect()` with `let ss: Vec[String] = ["a"]`); it should print 2, or a Nikaia refusal; suspected: the text-tier pass (text_tiers.nika) makes the target a collection of views with a lifetime the emitted code does not give; cause unknown beyond that
Needs: none
Changelog: Collecting the pairs iter() lends into a map works: `es.iter().collect()` into a HashMap, BTreeMap, HashSet or Vec of tuples copies each pair out instead of stopping with an internal error (#2601)
Issue: wrong I7: the cause is not the text-tier pass nor text at all; a Vec[(i64, i64)] gives the same NK1343 (HashMap<i64, i64> from &(i64, i64)): no step copied a lent tuple out before collect; complete otherwise
Friction: a cycle's first lower-std runs on the previous binary, so a wrong emitter change (here a doubled .cloned() in lowered/check_core_stmt.rs) breaks the next build and needs the lowered line undone by hand
Disk freed: none (target/nikaia-project-tests 1.8G, 15G free, no new entry over 100 MB)
Reviewed: e1b54919ad83978c525d33e61e26f0833a61c9be87ed8dbe52a69888a57e8345
Pushed: local a9d82583abaa12eea3ae86841f5686dcb19245e2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
