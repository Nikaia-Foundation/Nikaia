Result: done
Files: docs/specification/adr/adr-284.md docs/specification/30-nikaia-tooling.md
Commit: ADR-284 D36 and Part III: a WebAssembly library builds the entry points that touch only memory, and refuses the rest with NK1404
Body: ADR-284 gains D36 under WebAssembly (option A of #4148: on wasm32-unknown an entry point builds when its ledger entry is sync and its touches name no file(path), stdin, stdout, stderr, args, socket, clock, env or process(p); lock, handle(p), channel(p) are memory; anything else, and a pausing entry point, is refused at the declaration with NK1404 naming target, resource and call; each later row lifts its resource; B and C rejected); D22, D25, the grouping line, Date and Answers point at it. Part III 15.3 says it beside D35's text, 17.2 notes the missing wasm32 rows, and the fs availability table points at the refusal. Text only, no code.
Fixes: #4148
Tests: scripts/pre-push.nika green on the staged files (index, fmt, adr-refs, version); no code blocks added, so tests/specification is unchanged
Gate: green
Deviation: the issue names Part III "A.2 and 15.3"; A.2 is the panic appendix and has nothing on what a target builds, so the text went into 15.3 and 17.2 (the availability section) and a sentence beside the std::fs availability table
Found: none
Needs: none
Changelog: Specification — a WebAssembly library builds only the entry points that are sync and touch nothing outside memory, and refuses the rest at the declaration with NK1404 until Part III 17.2's wasm32 rows and the Promise bridge are built (ADR-284 D36)
Issue: broke I3: To build names Part III "A.2" where the target is described, but A.2 is the panic appendix; the availability rows are 17.2
Owner: none
Comment: #4149 ADR-284 D36 (from #4148) fixes the rule the lifted refusal must enforce: a wasm32-unknown entry point builds only when sync with touches free of file/stdin/stdout/stderr/args/socket/clock/env/process(p); the rest is NK1404 at the declaration.
Friction: none
Disk freed: none (no build, no tests run)
Reviewed: 3af2446cc8ff8acefa8ba1a8cb675216ff7dbe168363eedc0886940f183712f0
Pushed: local 4b78efcd1e75438230ea986e85723246779efd6f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
