Result: blocked
Pushed: none
Tests: none run; repro of the 414 errors by rustc --emit=metadata on the kept /root/.cache/nikaia/build-time/comptime/fc216382.../main.rs against the bundle deps: E0433 logic 302, node_id 65, json 35, runtime 2; E0425 hash::sha256_base85n/base85n_hex 4; E0277 strip_suffix 3, E0308 2, E0599 1 (the last six are cascades of the unresolved logic:: types; the same strip_suffix line compiles in lowered/bounds_walk.rs:1477)
Gate: green
Deviation: none, nothing committed
Found: the build-time sub-program of a compiler-package value is every unit of the package (comptime_tree.nika comptime_lowered_units, 9.3 MB main.rs) and its key is the digest of that whole text (comptime_bundle.nika:867 `comptime_bundle_digest(f"{program}\n{toolchain}\n{stamp}\n{level}\n{arch}")`), so with To build (1) done every edit to any compiler .nika makes lower-std redo ~300 s of derived inference plus ~750 s of rustc (the issue's own figures), against 60 G (~15 s) today; ADR-321 D4 keys a result by "each initialiser and everything it calls", which a sub-program pruned to the items reachable from the value and turn functions would meet and which would also drop all 414 errors for toml_name (it calls only meta::Field and String methods); no decision yet
Needs: supervisor decision: build To build (1) literally (std imports node_id/runtime for the compiler package, logic/json units into the sub-program via sysroot.rs dependency_ledgers, hash::base85n fns out of the `compiler` feature so the bundle has them) and accept the per-edit cost, or prune the sub-program to reachable items (ADR-321 D4) first, a new walker over items, types, impls and traits in comptime_tree.nika
Changelog: none
Issue: met I1-I13; To build (1) is concrete, but it does not weigh what a whole-package key costs every later lower-std once the run compiles
Comment: #3689 Blocked before building: once the bundle compiles, the build-time run's key is the whole 9.3 MB compiler text, so each compiler edit would cost lower-std ~300 s inference + ~750 s rustc; a sub-program pruned to what the value calls (ADR-321 D4) avoids both the cost and the 414 errors. Needs the supervisor's choice.
Friction: none beyond the repro (rustc on the kept main.rs needed -L dependency= of the host debug/deps as well as the bundle's, else E0463)
Disk freed: none; target/nikaia-project-tests 841M, / 9.9G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: #3715
