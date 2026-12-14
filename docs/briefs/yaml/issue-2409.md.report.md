Result: done
Files: packages/yaml/src/main.nika packages/yaml/nikaia.contracts packages/yaml/nikaia.derived packages/yaml/nikaia.lock packages/yaml/nikaia.proofs
Commit: yaml: an implicit key's single line is checked on its bytes, unchecked
Body: Commit 1 (A grammar's bytes(p) binds the names inside p, as text(p) does): check_grammar's grammar_a_text_call and emit_pattern's emit_is_a_binding_text take `bytes` beside `text`; the action prelude reads a bound bytes(p) raw (new std helper grammar::covered_raw over a Bytes, covered(..).as_bytes() over text), a guard reading it goes through a new __nikaia_covered_bytes rule; inside bytes(..) over a Bytes `any` stays the raw byte. Spec row of `x:p` (Part II 10) now names bytes(..). Commit 2: yaml's Key, KeyTail and FlowItem take bytes(..), one_line takes ref Bytes (t.find(10) == null). Rust added: grammar.rs covered_raw (10 lines, runtime helper beside covered/covered_bytes).
Fixes: #2409
Tests: issue probe prints 7 (was NK1117); new tests/compiler/tests/grammar_bytes_binds_the_names_inside green --both-settings, failed on the unfixed binary (NK1117 on v, k); tests/compiler --filter grammar 85/85; packages/yaml 36/36 (bounds unchanged); it -- grammar 95/95; clippy, fmt, pre-push green. Measure: events (overflow checks off, lto) on target/yaml-bench/inputs/deep.yaml callgrind 140,606,504 -> 129,965,747 Ir (-7.6 %), conditional mispredicts 297,350 -> 143,601; outputs of deep, small, large, scalars byte-identical.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: yaml checks an implicit key's single line on its bytes, without the UTF-8 check: events on the deep input 7.6 % fewer instructions.
Issue: complete
Friction: none
Disk freed: scratch bench build removed; target/nikaia-project-tests 3.6G, / 15G free; new cache entries over 100 MB: rlib/df8bcfe6 502M, yaml-facade/debug 1532M, build-time/df8bcfe6 418M
Reviewed: 2a9e11d99f036cce3bf22882208c3669cc66760cf7820af5e17a83993f1a3555
Pushed: local b10f07261e9666c1440d955da720917499559705
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
