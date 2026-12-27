Result: done
Pushed: none
Tests: callgrind counts of `nikaia check` on a loose file (literal comptime 162 M; call with cache hit 435 M; call, fresh workshop and bundle already built 747 M, all processes summed); 6 parallel runs sharing one fresh workshop and 3 parallel fully cold checks on one empty cache all printed 144, no `.partial` files left; findings in docs/briefs/performance/issue-556.findings.md
Gate: green
Deviation: the fully cold check (Cargo builds 75 rlibs and the 27 MB bundle dylib) is not counted: callgrind over that Cargo build does not fit a run, and there is no perf on this machine; it happens once per machine and every CLI build shares it
Found: none
Needs: none
Supervisor: 2026-11-18: accepted; a spike without commits, its counts are posted on #556, the owner answered in #2097 (alternative 2), built as #2153 (0.0.1446), the disk lookup before generating is #2149; #556 closed as done.
Changelog: none
Issue: broke I9: no To build list (a spike; Done when is a comment, which a builder without GitHub can only hand over as a Comment line); wrong premise: item 1's "in memory" workshop is not needed, since the bundle and its dependencies already live per machine under user_cache_dir() and loose-file builds already use user_cache_dir()/build-time as their workshop
Owner: none (answered by the owner 2026-11-18 in #2097: yes, alternative 2; build is #2153)
Comment: #556 Counted (callgrind, all processes, loose-file `nikaia check` of `comptime SIDE: i64 = square(12)`): literal comptime (scale of a D19 refusal) 162 M; cache hit 435 M, of which 256 M is comptime_computed generating the program before the key lookup and 17 M two `rustc -V`; fresh workshop with the bundle built 747 M (rustc 205 M, link 55 M, run 40 M); fully cold not counted (Cargo builds 75 rlibs and a 27 MB dylib, once per machine). On tmpfs a cold cache holds 369 MB; the workshop itself is 72 KB. Six parallel runs on one fresh workshop and three parallel cold checks on one empty cache came out right (unique_beside + rename, Cargo's lock); cleanup is the cache's prune under NIKAIA_CACHE_LIMIT. macOS and Windows have no default tmpfs; on Linux NIKAIA_CACHE_DIR=/dev/shm already gives one. Recommendation for a decision round: an implicit workshop at user_cache_dir()/build-time (specbook::workshop(), which loose-file builds already use) for Reads::default(), so check::check and its 52 test callers compute the value. D19 stays for an unwritable cache or a bundle that does not build. The test a_check_with_no_workshop_refuses_a_comptime_that_calls would then pass Workshop::none() explicitly.
Friction: the first fresh-workshop count hung for 12 minutes under valgrind on the io_uring wait; docs/measuring.md has the fix (NIKAIA_RUNTIME_CONFIG with io-method = "blocking"), but nothing in the issue or brief pointed to it for counting the compiler itself, and a plain kill did not stop valgrind.bin (kill -9 did)
Disk freed: /dev/shm scratch caches removed (3 x 369 MB); target/nikaia-project-tests 856M, / 12G free, no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
