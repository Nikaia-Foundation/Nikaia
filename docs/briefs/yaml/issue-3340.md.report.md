Result: partial
Files: benches/yaml/README.md
Commit: benches/yaml: the table at ee410d63; events ahead of saphyr-parser on every input, load behind only on small
Part: #3340
Reviewed: fad97598c09b569efe5459b627ef60ab511e1107e3de58ea9260ceb4f7de45c6
Pushed: local 783519398e81bdde4d71644310fb81c0e2c7ac05
Body: Measured on ee410d63 with benches/yaml/bench.nika (callgrind, checks off, outputs identical, 229/241 agreed suite cases): events small 618,208 vs saphyr-parser 626,242, events suite 4,905,256 vs 5,303,150, load suite 5,555,847 vs saphyr 5,916,838 are now ahead; load small 731,419 vs 712,779 is still behind, and that gap is all in the dynamic loader, since main counts 287.6k vs saphyr's 300.1k; benches/yaml/README.md has the new table and says both open points. No code changed: the patches, #3337, #3338, #3339 and #3321 had already landed.
Tests: pre-push green on the README; bench.nika full run (16m52s) checked every program's output byte for byte before counting; no compiler or package change, so no package tests were run
Gate: green
Deviation: none
Found: load small (target/yaml-bench/bin/load.off inputs/small.yaml, built by benches/yaml/bench.nika at ee410d63, checks off) counts 731,419 Ir against saphyr::Yaml's 712,779, and the whole gap is in ld.so: _dl_start inclusive 341,414 vs 312,324, _dl_lookup_symbol_x 114,391 vs 94,433. The Nikaia binary imports 91 dynamic symbols to saphyr's 63 (extra: pthread_create/join/detach/key_*/attr_*/setname_np, eventfd, opendir/readdir64/closedir/dirfd, clock_gettime, clock_nanosleep, dlsym, sched_getaffinity, sched_yield, writev, mmap, isatty, exit, memcmp, __cxa_thread_atexit_impl, _Unwind_GetCFA) and has 775 R_X86_64_RELATIVE relocations to 372; the program's own main is ahead (287,584 vs 300,110). Fewer runtime imports, or static linking of program builds, would close it; no decision yet. Suspected: the runtime's lazily started parts (crates/unsafe/task-block, nikaia_std runtime) are still linked and imported though small never starts them.
Found: events scalars rose from 86.85 M Ir (11936c0eb's commit message, after) to 93.24 M (README's #3196 note, before, on ea323aa9) and is 92,208,565 at ee410d63 (target/yaml-bench/bin/events.off inputs/scalars.yaml from benches/yaml/bench.nika, checks off); 55 % is the bench program's lines closure with escaped inlined (a per-character out.push(c) over t.scalars). Cause unknown; suspected among 11936c0eb..ea323aa92: d9e348a50 / c62791140 / f31445bff (task-block places, ADR-327 D19) or 05bb5839e (nikaia.lock pins Cargo's crates); a bisect building the compiler at each needs its own run.
Needs: supervisor decision on load small's dynamic-loader gap (fewer runtime imports or static program builds)
Changelog: none
Issue: wrong I7: "Startup ... is all of small's gap" (#3337) was only part of it; after #3337 load small is still 18.6k behind, all of it in ld.so symbol lookups and relocations of the runtime's imports; broke I8: "no case is slower than before" names no reference commit, so a regression from another commit (events scalars) is ambiguous against it
Friction: target/yaml-me2, target/yaml-load2 and target/yaml-bench named by the issue no longer existed, so the full 17-minute bench had to run to get the saphyr binaries
Disk freed: target/yaml-bench (759 MB) deleted; target/nikaia-project-tests 4.2G, / 6.3G free after it; no cache entry over 100 MB created
Comment: #3337 after this, load small is still 18.6k Ir behind saphyr, and all of it is in ld.so (91 imported symbols vs 63, 775 relative relocations vs 372); the program's main is ahead
Supervisor: 2026-12-13: accepted (partial); events lead saphyr on every input; load small waits for #3705 (decided: a program links only the runtime parts it reaches) and the scalars regression for #3706; #3340 is queued again once both are closed
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
