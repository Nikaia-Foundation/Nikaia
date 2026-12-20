1. **Most time:** the uncached `lower-std` runs on a `git archive` copy, about 4 to 12 minutes each. I ran six or more measurements before I had the right cause. My first fixes were guesses from reading `main.rs`, and two of them did not shrink the program. A temporary `host.trace` of the reach pieces, plus an awk chain-finder, found the real root in one round: `use std::text` is kept always and reads `text` as a word. I should have traced first.
2. **Looked up:** how build-time runs are cut by reach (`comptime_reach_kept`, `ComptimePiece`), that `NIKAIA_WRAPPER_TRACE` collects `host.trace` lines, where the build-time cache lives (`~/.cache/nikaia/build-time/comptime/<hash>/main.rs`), and that lowering drops unused impl methods and defaults. That last one meant a test edit had to sit in a field name to change the program text.
3. **Checks:**
   - Useful: the cold, comment-only and Found's-change lowerings; the moved test with `--both-settings`; the filters comptime, build_time, members, grammar_members, attribute and a_comptime_is_not_rebuilt; the fixpoint; pre-push.
   - Wasted: two full measurements, on the 3-fix and 4-fix binaries, made before tracing. The first broad filter run was also repeated after later fixes.
   - The final check after the driver's interruption was needed: the work had been moved to a wip commit.
4. **One change:** builder.md could say: "for a too-large build-time program, trace the reach (`host.trace` of kept pieces, `NIKAIA_WRAPPER_TRACE`) before any fix".
5. **What the issue lacked:**
   - `knowledge: Lowering | a build-time run's program is cut by the word reach in comptime_tree.nika (comptime_piece); its size is the first figure to read.`
   - `wrong I7`: the issue's cause, "infers the whole package once per call", was unmarked and not the main cost. The program kept most of the compiler through over-wide reach words, and it did not compile.
6. Traps:
   - `Fact: Lowering | the word reach of a build-time run (comptime_tree.nika) keeps every item whose name equals any word read, so a kept-always piece (an import) reading a common word like `text` pulls in most of a package.`
   - `Fact: Core | a session killed by the driver leaves its uncommitted work as a wip commit on a claude/* branch (git reflog shows it); re-apply it with cherry-pick --no-commit.`
7. Work area:
   - `Fact: Lowering | measure a toml.nika change with lower-std --sysroot COPY/crates on a git-archive copy and a fresh NIKAIA_LOWER_CACHE_SALT; on 2026-12-19 at 6abdd2949, a comment-only change took 213.6 s cold and 125.8 s warm, and the Found's name: change 143.9 s after a22c29c2 (707.7 s and rc 1 before).`
   - `Fact: Lowering | the toml_name build-time program was 600 KB before a22c29c2 and 42 KB after (2026-12-19).`

**Report note:** the supervisor asked to infer the package once per package, not once per call, and I did not build that. The report names it under `Deviation:`.
