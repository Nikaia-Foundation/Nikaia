Result: done
Files: docs/specification/adr/adr-284.md docs/specification/30-nikaia-tooling.md
Commit: ADR-284 D35 and Part III: a panic in a WebAssembly library traps, and the generated .js keeps D8's contract over it
Body: ADR-284 gains D35 under WebAssembly (option A of #4147: hook writes message and site to last_error; the .js turns a RuntimeError into E_PANICKED, poisons the instance, and shutdown+init re-instantiate the compiled module with fresh memory; wrappers unchanged, inert on wasm32; B and C rejected); D8, D22, the grouping line, Date and Answers point at it. Part III A.2 and 15.3 name the library case. Text only, no code.
Fixes: #4147
Tests: pre-push.nika green (index, fmt, adr-refs, badges, version); no code blocks added, so tests/specification is unchanged
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Specification — a panic in a WebAssembly library traps; its generated .js reports E_PANICKED with the hook's message, poisons the instance and re-instantiates it on shutdown + init (ADR-284 D35)
Issue: complete
Friction: none
Disk freed: none
Reviewed: a88927c70ba86474c260bf7c75ef7e4cb6adf88d193555b043724355c19d6edf
Pushed: local 39fd8a54ca7a9d120d582d55845e0110d8b1b40c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
