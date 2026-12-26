1. **Most time:** waiting for the cold build of the solver program (88 s, plus the background wait) and the pinning test run. Finding the fix took only about 4 turns: `project_lower.nika` itself has a #2395 comment right at `host.cached()`.
2. **Looked up:** how to trace inferences (`NIKAIA_WRAPPER_TRACE`, the `<crate> ledger inferred` line) and which package is "the solver program" (`packages/logic/rod`). The brief could have named both.
3. **Checks:** the binary-vs-HEAD check, reading the source, `git log --grep=2395`, the cold build with the trace, and the existing pinning test. The pinning test was slightly redundant: the driver's suite runs it anyway. Nothing else was wasted.
4. **Change that would save most:** when the driver files a `Found:` as an issue, it could first run `git log -400 --grep` on the issue's function names and attach any `Fixes #N` commit that touches them. #2386 was filed from #1949's run, and #2395 fixed the same cause shortly after.
5. **What the issue lacked:**
   - `broke I5`: no reproduction command, no trace variable, and the solver program's path was not named.
   - `rules-gap`: nothing cross-references a sibling issue filed for the same cause (#2395 duplicates #2386).
   - `knowledge: Core | NIKAIA_WRAPPER_TRACE=FILE on nikaia build writes one "<crate> ledger inferred" line per ledger inference, which counts inferences per build.`
6. Fact: Core | A `Found:`-filed issue often duplicates one fixed under a sibling number; read the comments at the cited function and `git log -S` on it before anything else.
7. Fact: CI and caches | A cold `NIKAIA_CACHE_DIR=<fresh> NIKAIA_WRAPPER_TRACE=T nikaia build` of a git-archive copy of `packages/logic/rod` took 88 s, with one ledger inference per crate (2026-12-12, 42d9dd4ff, target/fast).
