Result: done
Files: crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/for_takes_beside_a_list_pushed_alike.nika tests/compiler/tests/for_takes_beside_a_list_pushed_alike.stdout
Commit: A `for` at a list's last use takes the elements beside another list pushed the same names (ADR-views-v5 D34)
Body: `a_list_viewed_after` counted every list a statement pushes into as filled from the walked list once the statement named it, even where it named it only as the receiver of a `push` (`proved.push(name)` beside `starts.push((name, 1))`), so a later read of `starts` kept `for name in proved` lending (NK1102). New `a_list_only_pushed_to` (check_takes.nika): a statement that names the list only as a `push` receiver fills nothing from it. Test for_takes_beside_a_list_pushed_alike (NK1102 on the unfixed compiler).
Part: #3800
Changelog: A `for` over a list at its last use takes the elements also where an earlier statement pushed the same values into that list and into another list read after the loop.
Reviewed: 4db7810b3bb255cf72eea6185364d0f4557534dacc211b4f157002b5eb31c44e
Pushed: local 86b6721dd1aacc380488cb6895b370c633de24de
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Wc6qsxoFp3VVcFG
