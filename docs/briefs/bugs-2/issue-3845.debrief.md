1. Most of the time went on naming the fixing commit: the probe passed on my first run. After that came long `git log` searches and finding a compiler old enough to fail. No build was needed.
2. I looked up which commits touched a caught function value's failure (#3836, #3835), and that `a_handler_prints_and_passes_its_parameters_failure_on` (#3843) already pinned most of the shape. The brief could have listed both.
3. I ran 18 probe programs on HEAD, most also on a compiler of 2026-12-22 07:27, then the new test with `--both-settings` and pre-push. Wasted: `probe.nika --file` with an absolute path (refused), three probes with one-line lambda bodies that did not parse, and a `git log -L` with a bad pattern.
4. Best change: have the driver run the issue's probe on HEAD before queuing and, when it passes, hand over the `tests/compiler/tests` files and commits that name neighbouring issues.
5. What the issue lacked:
   - `broke I5`: the probe was not copied whole; `Boom` and its `impl Error` were missing.
   - `rules-gap`: the commit of the binary that produced the output is not named. The quoted `Thrown<E>` message did not appear on the 2026-12-22 compiler, so I could not identify what changed it.
   - `wrong I7`: the suspected `caught_boxed` cause did not hold on that compiler: a handler that only read `error.message()` ran, and `throw error` into a sum failed.
6. Traps:
   - `Fact: Probes | scripts/probe.nika -- --file takes only a path relative to the working directory; run a scratchpad file with target/fast/nikaia run FILE.`
   - `Fact: Probes | Two statements on one line need a ; between them, also after an if block's }, or the parser says "Expected } here".`
   - `Fact: Probes | Older compilers may remain under target/*/build/nikaia/*/out/nikaia; run one with NIKAIA_SYSROOT set to the crates/ of a git archive from its date to get a fails-before without a build.`
7. `Fact: none` (no topic section was named, and I measured no figures).
