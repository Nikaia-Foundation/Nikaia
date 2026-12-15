Result: done
Files: crates/nikaia-std/src/runtime/hash.nika crates/nikaia-std/src/runtime/table.nika crates/nikaia-std/src/runtime/lowered/hash.rs crates/nikaia-std/src/runtime/lowered/table.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/nikaia.proofs
Commit: std's map table keeps its insert out of line; same_text checks the query's length
Body: MapTable::insert is @inline(never): inlined through a vacant entry's insert_entry, its second probe grew benches/brc/naive.nika's main closure past LLVM's limit, so it was not inlined into block_on and kept its lines() state and key length on the stack (naive on the switched std 394.97 M -> 383.86 M Ir, hashbrown 370.13 M). same_text checks `len < 8` (4, 1) for `n < 8`: the same once n == len, still proved, but loop-invariant, so LLVM folds it (3.4 M on naive). Part of the work for #3754.
Part: #3754
Changelog: none
Reviewed: b2cd9e86d928d7945b79429de45838386b904ca571afa33a1be61d89c00cbe44
Pushed: local 6f0f4e6af335270e0b90bcb5fefeee880d86c120
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
