Result: done
Files: packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_sat.nika packages/logic/src/sv_smt.nika packages/logic/tests/a_c_inference_entering_rule_takes_its_case_count.nika packages/logic/tests/a_c_inference_entering_rule_takes_its_case_count.stdout tests/compiler/tests/solver_regress.stdout
Commit: logic: learned clauses minimized only where the core searches the whole query
Part: #4075
Changelog: Learned-clause minimization stays off in the CDCL(T) search with partial theory checks, where it cost c_inference two files at 10 s; the core's own solve and whole-query pseudo-Boolean search keep it.
Reviewed: 501020116b029357fdd81e13a8488ace0b132b4915f281b5ce65d17b3768a5be
Pushed: local b4a6e4dea6c54a6ebd7980126d4770bcca1f511a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
