Result: done
Files: docs/decision-2383-memory.md
Commit: docs: decision basis for how programs get, reuse and free memory, measured (#2383)
Body: A study, no allocator changed. Counted on e9d6d76e0 (callgrind, DHAT, same output in every row): glibc's malloc.c is 30.1 % of check --bounds scripts/gate.nika (1,217.4 M), 31.1 % of drive.nika (34,791 M), plus 5.5 % in the __rust_alloc shims and Counting; mimalloc 2.1.7 by LD_PRELOAD takes gate to 970.5 M (-20.3 %), game.nika -20.0 %, drive -21.9 %, jemalloc -14.0/-13.8/-16.4 %, glibc tcache_count=1000 -8.2 %, mxfast=0 +5.1 %; peak RSS about equal. DHAT gate: 1.77 M blocks, 57 % of 16 B or less, 59 % freed within 10,000 instructions, led by the checker's visitor child lists. binary-trees depth 14: Nikaia's task block 446.8 M against a Rust bump arena per tree 208.5 M (-53 %) and Rust Box on glibc 812.5 M. Recommendation: A mimalloc behind Counting (owner: a C dependency, #1493), B arenas per loop turn as #1457's build, C buffer reuse as a lowering, D deferred frees not on their own.
Part: #2383
Pushed: local b21aec11b04b06e44a736bf3f0cbfe1cbaad2eb5
Tests: nikaia run scripts/pre-push.nika green with the file staged (index, fmt, adr-refs, badges, version); a document only, no code test touched
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I9: a study issue with no To build list (the driver swapped it to decision for that); the To find out list stood in for it and was enough to plan from
Owner: Which steps of docs/decision-2383-memory.md section 5 are filed: A (mimalloc behind Counting, -20 % to -22 % per compile, a new C dependency), B (a bump region per loop turn, #1457, binary-trees 446.8 M to about 208.5 M), C (reuse of a dropped list's buffer as a lowering)?
Comment: #2383 Decision paper: docs/decision-2383-memory.md (commit "docs: decision basis for how programs get, reuse and free memory, measured"). Measured on e9d6d76e0: glibc malloc is 30-31 % of a compile plus 5.5 % shims/Counting; mimalloc via LD_PRELOAD -20.3 % on check --bounds gate.nika, -20.0 % game.nika, -21.9 % drive.nika (jemalloc -14 to -16 %, glibc tcache_count=1000 -8 %), same output, same peak RSS; 57 % of the blocks are 16 B or less and 59 % die within 10,000 instructions (checker visitor lists lead); binary-trees: task block 446.8 M, bump arena per tree 208.5 M. Recommendation: A mimalloc behind Counting, B a region per loop turn (#1457), C buffer reuse as a lowering, D not alone. The steps are filed after the owner's choice.
Comment: #1493 Measured for the choice of the default allocator outside a task's block (docs/decision-2383-memory.md): mimalloc 2.1.7 costs about 27-29 instructions a call against glibc's 107-113, and takes 20-22 % off a compile with the same output and peak memory; jemalloc 14-16 %.
Friction: a plain `nikaia check crates/nikaia-std/src/compiler/libraries.nika` (the file docs/builder-facts.md's native-build table measures) ran over 8 CPU-minutes and 1.7 GB before I stopped it, not the 102 M instructions the table suggests; the perf.baseline rows were the usable workloads
Disk freed: scratch binary-trees build target and callgrind/DHAT outputs deleted; target/nikaia-project-tests 1.9G, / 8.0G free (80 %), no new cache entry over 100 MB
Reviewed: edc84eb43bb1d42125dd19df885534505063cdab6c2e1acb5958e28e681f8123
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
