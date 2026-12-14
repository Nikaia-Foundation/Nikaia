Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/for_takes_text_kept_by_inference.nika tests/compiler/tests/for_takes_text_kept_by_inference.stdout
Commit: A `for` over text at its last use takes the elements where the callee keeps its parameter by inference (ADR-views-v5 D34)
Body: The tier pass runs at parse time, before keep inference, so it saw only written `keep`. New `kept_params_of` (check_takes.nika) finds the keeps from the written words: the parameters written `keep`, plus each by-value parameter (not `ref`, not `mut`) that its body hands on whole as a taking walk hands an element (`a_name_handed_on`: to a kept position, to a `push`-like method, into a literal, or assigned; a `return` does not count, since a returned text parameter is a view, D12). It runs to a fixpoint over the file's free functions. `a_taking_text_walk` now takes these positions. The tier pass (TierWalk.kept_params) and the checker (check_core_stmt) read the same map, so they decide alike. Missing an inferred keep leaves the loop lending (NK1102 with the `.clone()` help, as before). Counting one too many lets the loop take where lending would also do, which is still correct.
Fixes: #3793
Tests: new for_takes_text_kept_by_inference (both settings) fails on HEAD's binary (NK1102 at `put(w, kept)` and `put_on(w, kept)`) and passes after; the issue's probe prints 2 and lowers `for w in words` with no `.iter()`; `--filter for_` 98/99, `--filter keep` 239/239, `--filter lent_element` 3/3, it `text_tiers::` 56/56, clippy clean, pre-push green; a_part_of_a_for_binding_is_stored_as_a_view fails (NK2106 on `n.raw`) on HEAD's binary as well, so it is red on develop and not from this change
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `for` over a list of text at the list's last use takes its elements also when it hands one to a function that keeps the parameter without a written `keep` (`fn put(w: String, mut into: Vec[String]) { into.push(w) }`), directly or through another function, with no `.clone()`.
Issue: complete
Friction: none
Reviewed: 98d3e96d4e291780cb6628dab65b3b8256f4fe414771e1a9bf32f14705eb04eb
Pushed: local 775727840b7fdbe8179a3307dd36f605c3cbbced
Disk freed: cache 1.9G (NIKAIA_CACHE_LIMIT 2G), / 43G free, no new cache entry over 100 MB; scratch target/s3793 removed
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Wc6qsxoFp3VVcFG
