Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/view_changes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_argument_reads_the_list_whose_element_it_changes.nika tests/compiler/tests/an_argument_reads_the_list_whose_element_it_changes.stdout tests/compiler/tests/an_element_is_extended_in_place.nika tests/compiler/tests/an_element_is_extended_in_place.stdout
Commit: An argument may read the list whose element the method changes, and `extend` changes an element in place
Body: `w[0].push(w[1][1])` binds the argument before `w` is lent, by path (`self.w[0].push(self.k)` is written as before). The receiver's index is bound first where it reads the list (`w[w.len() - 1].push(1)`) or does something, so the written order holds. Fixed beside it: `w[0].extend([1, 2])`, `extend(xs.clone())` and `extend(xs[0..<1])` wrote the element as a read (E0596), and `xs.extend(xs.clone())` skipped the copy it is written as (E0502).
Fixes: #1206
Changelog: An argument may read the list whose element the method changes (`w[0].push(w[1][1])`, `self.w[a].push(self.w[b][1])`), an index of that element may read the list (`w[w.len() - 1].push(1)`), and `extend` on an element (`w[0].extend([1, 2])`) changes it in place.
Reviewed: 1d222ef394dff85a3bc4d9cba25873843b6dace2f3f3dc3f7544be6e1f5eadc4
Pushed: local e51dd1e9470baf2abd5da9cc4ffe8dc9b56aaaae
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
