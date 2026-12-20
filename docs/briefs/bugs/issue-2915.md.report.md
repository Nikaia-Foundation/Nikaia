Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered/bounds_proven.rs crates/nikaia-std/src/compiler/lowered/check_texts.rs crates/nikaia-std/src/compiler/lowered/render.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/src/tier_literal_let_beside.nika tests/compiler/src/tier_literal_let_beside_caller.nika tests/compiler/tests/a_literal_let_kept_by_another_file_is_declared_owned.nika tests/compiler/tests/a_literal_let_kept_by_another_file_is_declared_owned.stdout tests/compiler/tests/a_literal_name_into_a_kept_string_option_beside_is_refused.nika tests/compiler/tests/a_literal_name_into_a_kept_string_option_beside_is_refused.stdout tests/compiler/nikaia.contracts tests/compiler/nikaia.derived tests/compiler/nikaia.lock tests/compiler/nikaia.proofs
Commit: A name bound to a literal handed to another file's owning parameter is declared String (ADR-282 D17)
Body: text_tiers.nika's call flow for a callee the file cannot see (another file's function) now runs owned_literal_lets on each argument not lent, as kept_unseen already did for positions, so D17 reaches calls across files; the lowered tools re-lowered (3 literal lets in bounds_proven, check_texts, render now String); #2821's test re-recorded: its plain-let case builds instead of NK1102, which D25 keeps only as a backstop.
Fixes: #2915
Tests: new a_literal_let_kept_by_another_file_is_declared_owned failed before (two NK1102 on the old binary), passes --both-settings; it text_tiers:: 58 ok; tests/compiler --filter literal 92 ok (after the re-record), tier_ 4 ok; lower-std fixpoint clean; clippy, fmt clean
Gate: green
Deviation: re-recorded a_literal_name_into_a_kept_string_option_beside_is_refused (#2821) to the built output; its name still says refused, its comment says both forms build
Found: none
Needs: none
Changelog: A text-literal name passed to another file's owning parameter builds | `let help = "…"` passed to a `String` or `String?` parameter that a function in another file of the package keeps is now declared `String` (ADR-282 D17), not refused with NK1102.
Issue: wrong I7: not tools-only, two-file user packages failed too; the cause was D17 not reaching another file's function in text_tiers.nika's unseen-callee call flow, not the tools lowering
Friction: none
Reviewed: b59aa9e9e9a9a9268298f3a2d61a0c399abe03fc92bd38fbea409935da822e95
Pushed: local 805a35716a0247addaa6007b19fe9314c7d0184e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Disk freed: none; cache target/nikaia-project-tests 2.7G, / 7.8G free (80%), no new cache entry over 100 MB
Supervisor: 2026-12-02: auto-accepted (Result/Deviation as written)
