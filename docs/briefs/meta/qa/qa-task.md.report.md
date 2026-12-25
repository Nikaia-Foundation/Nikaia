Result: done
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/tests/it/function_values.rs
Commit: Four indexes of the method-by-path values are guarded; its test expects `mut P`
Body: Both red steps came from "A function or method named by its path is a value like one named by its bare name": four unguarded fixed indexes in emit_core_args.nika (unproved index grew 972 to 975), and `P::merge`, a `ref mut self` method, now reads `fn(mut P, keep P) sync` on purpose, which function_values still expected without `mut`.
Pushed: local fd57e4ce52a48c261c2f60d788fd6cd90f3394e3
Tests: it function_values:: 9 passed; tests/compiler --both-settings filters function_value, by_its_path, named_by_self, call_through_self green; unproved --check exits 0 (compiler index 971, ledger 972); fmt, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: f265874420eec087c1841bc44c3c230ac488610449baaf2fe780d1d15111fce9
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
