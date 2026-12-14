Result: partial
Files: tests/compiler/tests/known/for_takes_a_field_of_the_element.nika tests/compiler/tests/known/for_takes_a_field_of_the_element.stdout
Commit: Known defect: a `for` at a list's last use hands out a field of the element only after `.drain()` (#3811)
Body: The probe as a known defect (docs/issues.md I5a): `for d in docs { roots.push(d.root) }` over a `let` a call made is NK1131/NK2106 today, though ADR-views-v5 D34 takes the elements there; the `.drain()` form prints the .stdout.
Part: #3811
Reviewed: baffd996d72735d89f7e01ab3cdd7bfb4d49cd818b87a96f8156a7d55f8708c0
Pushed: local 92b97abda3176775e26d0ad12d0b2fc2399bd0df
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Wc6qsxoFp3VVcFG
