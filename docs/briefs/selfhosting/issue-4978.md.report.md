Result: done
Files: docs/specification/10-nikaia-light.md docs/specification/adr/adr-307.md tests/compiler/tests/known/a_doc_comment_with_nothing_after_it_is_refused.nika tests/compiler/tests/known/a_doc_comment_with_nothing_after_it_is_refused.stderr
Commit: Specification: a `///` that nothing follows is refused, as ADR-grammar-syntax-v1 D19 says
Body: Part I chapter 2 and ADR-307 D4 called a `///` with no item, field or variant after it an ordinary comment; D19, the later decision, refuses it, and both now say so. Until the switch to the Nikaia grammar (#557) the compiler still accepts it: on a file holding only `/// doc`, `nikaia check` prints `Checked` and `nikaia grammars` prints `only the Nikaia grammar refuses it: refused: unexpected end of input`. The known defect pins the refusal and names #557, which moves it into `tests/`. Before `comptime`, `extern`, `grammar`, `impl`, `test` and `use` both grammars accept a `///` and the compiler's own sources write it there, so both texts keep it an ordinary comment in those places. No page of guide/ or website/ repeats the old rule.
Fixes: #4978
Tests: `nikaia test --known --filter a_doc_comment_with_nothing` 1 run, still fails as meant; its .stderr is not from a run of the Nikaia grammar's own refusal but from `@a` in place of `/// doc`, which ends at the same place and which `nikaia grammars` reports refused by both with the same finding; check-adr-refs.nika green; the specification example prints EXPECTED.txt unchanged; pre-push.nika on the staged files green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #557 The switch to the Nikaia grammar must move tests/compiler/tests/known/a_doc_comment_with_nothing_after_it_is_refused.nika into tests/ (`nikaia test --known`) and drop the last sentence of the amendment in ADR-307 D4 ("until then the compiler accepts it"). A `///` before a parameter, and before a `rule` inside a `grammar` block, is refused from then on too.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.9G, 33G free, no new entry
Reviewed: 28712f57aceb7832e1bb60f1b892de2dbde21fb712087c70a7ffa1c722930565
Pushed: local 656978fa4168129e29843468ed36c067756a6bee
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
