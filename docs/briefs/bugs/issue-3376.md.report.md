Result: partial
Files: none
Commit: none
Part: #3376
Pushed: none
Tests: probe on develop 069dfc5a1 (engine 9562bd0): examples/1brc.nika, 100k rows, callgrind; hot fn winnow_grammar::rt::accepted<..Summary..> holds 0 `movabs $0xffffffff00000000` (temp kept in r14d, stored with a 32-bit `mov %r14d,0x40(%rsp)`), brc 17,361,192 Ir (repeat 17,330,534); temp widened to i64 now costs more: 17,671,915 (`as i32` at the uses) and 17,494,201 (i64 throughout Stats)
Gate: green
Deviation: no pin test: a tests/compiler program cannot check machine code, and the brc perfgate row (46687694, tolerance 1 %) is coarser than the 2.1-per-row (about 0.45 %) carry
Found: none
Needs: supervisor decision: close #3376 as no longer reproducing on develop, without a pin test (no guard short of an asm check can hold 0.45 %)
Changelog: none
Issue: wrong I7: the lane carry is gone with today's compiler and std on every engine that still builds: 9562bd0, 3a1f20e, 8fdaf9c and 370f797 (the first commit after 2909ed0) all give 0 masks; 2909ed0 itself no longer builds today's nikaia-std, so the fix is not attributable to an engine commit and probably lies in the Nikaia emitter between 2026-12-06 and 069dfc5a1 (not bisected)
Owner: none
Comment: #3376 Not reproducible on develop 069dfc5a1: 1brc's hot fold (accepted<..Summary..>) has 0 lane-merge masks (`movabs $0xffffffff00000000`), with engines 9562bd0, 3a1f20e, 8fdaf9c and 370f797 built against today's compiler; widening temp to i64 now costs +133k to +311k Ir per 100k rows instead of saving 2.1 a row; brc is 17,361,192 Ir per 100k rows. No winnow-grammar PR is needed.
Friction: the project build's engine is baked into the compiler (env! NIKAIA_RUNTIME_WINNOW_GRAMMAR, crates/nikaia/src/project.rs:5678), so neither a `.cargo/config` [patch] nor a sysroot Cargo.toml edit swaps it; an engine swap meant capturing cargo's env and re-running it by hand
Disk freed: 424M scratch (tgt, head, targets); target/nikaia-project-tests 2.0G; / 7.1G free of 252G (82 %); no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: accepted; #3376 closed as no longer reproducing, without a pin test
