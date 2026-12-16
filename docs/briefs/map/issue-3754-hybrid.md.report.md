Result: partial: item 1 built and measured (naive +6.7 %); item 2 traced, its cause not fixed; item 3 not applied, the switch stays off develop
Files: benches/map/README.md benches/map/switch.patch crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/table.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/src/runtime/table.nika
Commit: std's map table finds by index for the entry; the hybrid measured
Body: runtime/table.nika gains `find_index`, the probe of `find` answering the bucket's index, and makes `index_of` pub; switch.patch now has `HashMap::entry` on `find_index`, `OccupiedEntry` holding `index: i64` (its unsafe Send/Sync impls dropped), and `insert_entry` turning `insert`'s slot into the index. `find`, `find_or_insert` and `insert` still hand back the slot (supervisor decision, 2026-12-15). With the switch, against hashbrown: knuc +3.6 %, churn +4.5 %, std_map brc +4.2 %, 1brc +3.4 %, naive +6.7 %, k-nucleotide 0.0 %, binary-trees 0. The per-instruction trace of naive's +24.8 M is in benches/map/README.md: about 10 instructions a row are stack traffic (the rest of the text `lines()` walks at [rsp+0x40], the key length at [rsp], [rsp+0x48]/[rsp+0x130]), about 6 work the bucket address out of the index again, about 4 are `same_text`'s `n < 8`, which LLVM does not fold here. Ruled out: equality handed by value (396.5 M) and the entry holding the slot made after the index probe (394.06 M). --bounds of table.nika: 25 indexes, 24 proved (reference 15 of 21); 212 operations, 195 proved; --asserts 230 of 230. No Rust added outside the lowered output.
Part: #3754
Pushed: local 619fe4981ec3f74bb71859354c146814384dad2e
Tests: drive_proved passes (`nikaia test --filter drive_proved`); pre-push green with the files staged (expectations green, 875 tests); `cargo build --profile fast -p nikaia` clean apart from an existing `unused_mut` warning in lowered/table.rs `resize`, which is already on HEAD; lower-std fixpoint clean; `measure.nika` outputs identical byte for byte on all seven workloads
Gate: green
Deviation: item 3 (apply the switch) not done: naive is +6.7 % against hashbrown, over the 5 % rule. The cost is in the program's main closure, which hashbrown's build inlines into `block_on` and the table's does not. It shows as register pressure around `str::lines()` and the entry
Found: none
Needs: none
Changelog: none
Issue: rules-gap: What is left item 2 names "which values live on the stack and why" but gives no stop rule once the cause is spread over LLVM's register allocation of one big loop rather than one line; the issue should say what a run does when no single fix site exists
Comment: #3754 Hybrid round: entry on the index (`find_index`), find/insert keep handing back the slot. With the switch: knuc +3.6 %, churn +4.5 %, std_map brc +4.2 %, 1brc +3.4 %, naive +6.7 %, k-nucleotide 0.0 %, binary-trees 0. naive's +24.8 M is all in its main closure (not inlined into block_on, unlike hashbrown's): about 10 instructions a row of stack traffic around lines() and the key length, 6 for the index-to-slot address, 4 for an unfolded `n < 8` in same_text. Ruled out: equality by value, slot made after an index probe (-0.9 M). Figures and trace in benches/map/README.md.
Friction: none
Disk freed: debug builds and scratch copies removed; target/nikaia-project-tests 2.1G, / 13G free (82 %), no new cache entry over 100 MB
Reviewed: a725751518572d4a6d4f8d33c81e5b662d5d0c4d8c1bcc1eec5416888edc5ebc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-15: accepted. Next round #3754 inline: the closure's inlining, same_text's n < 8, the slot address once; stop rule added to the issue.
