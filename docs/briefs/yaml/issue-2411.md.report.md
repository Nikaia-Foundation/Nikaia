Result: done
Files: benches/yaml/README.md packages/yaml/nikaia.contracts packages/yaml/nikaia.derived packages/yaml/nikaia.lock packages/yaml/nikaia.proofs packages/yaml/src/main.nika packages/yaml/tests/bounds.stdout
Commit: yaml: count the indentation below a line's end once, in the fold that reads the blank lines
Body: Reproduced on HEAD (b10f0726): callgrind of benches/yaml events.off (checks off) on deep counted 129,965,710 Ir, parse_Blanks_inner self 9.2M plus parse_Block_inner's alternatives 12.0M (each re-counting `m:count(" ")`). Cause traced: Blanks' BlankOrLast scans a content line's spaces and fails, then Block counts them again (packages/yaml/src/main.nika, rules Blanks, Block). Fix: new rule Indentation -> i64 (`m:count(" ")` then `fold(BlankThenSpaces, no_line, ...)`, each step a blank line's rest and the next line's spaces, failing at a content line's first character), Unmarked(m) (the document-marker check only at column 0) and BlockAt(m, n) (Block's three alternatives on a count taken once; Block itself is `not(Marker) m:count(" ") BlockAt`). The three sites `Eol Blanks v:Block` (DocAfter, Propped's line-below alternative, After) read `Eol i:Indentation Unmarked(i) v:BlockAt(.., i, ..)`. Deep 129.97M -> 121.23M Ir (-6.7 %), events output md5-identical on deep and large. bounds.stdout: line numbers only. No behaviour change, so no fails-before test.
Fixes: #2411
Pushed: local e8872d3218af40ce0bd8bc3d3578b3f734fbaaee
Tests: nikaia test --project packages/yaml: 36 passed after re-recording bounds.stdout (line numbers only); callgrind deep events.off before/after with identical outputs on deep and large; pre-push green (page-examples skipped)
Gate: green
Deviation: no tests/compiler/tests test that failed before: the change is a cost, not a behaviour; the yaml package's 36 tests pass unchanged and the bench outputs are byte-identical
Found: grammar fold refuses no plain value as its init: `grammar G { rule WS = "" -> { }  entry rule top -> i64 = m:count(" ") r:fold(N, m, fn(_a, b) { b }) -> { r }  rule N -> i64 = "x" -> { 1 } }` with `fn main() throws { println(f"{G::top("  xx")}") }` gives NK1343 (rustc: expected a `FnMut()` closure, found `i64`, at fold_recording); Part II 12.6 says init is a type or a function, so the checker should refuse it with an NK code naming that; written `fold(N, fn { m }, fn(_a, b) { b })` it gives NK1245 "can't tell what type", although 12.6 admits a function `fn { … }`; cause unknown (suspected the fold argument check of check_grammar)
Needs: none
Changelog: yaml counts the indentation below a line once instead of twice: events on the deep input 6.7 % fewer instructions
Issue: complete
Friction: a first `nikaia test --project packages/yaml` was killed (exit 137) mid-run with no output; the rerun after a rebuild passed
Disk freed: scratch bench build target removed; target/nikaia-project-tests 3.7G, / 6.0G free; new entries over 100 MB: rlib/f322489f... 280 MB, yaml-facade/debug 2040 MB
Reviewed: f44a798bd0bb57095c0440daba1dbd22110595161a9045ed514f27e511211533
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-11-20: auto-accepted (Result/Deviation as written)
