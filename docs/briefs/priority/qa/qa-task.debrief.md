1. **Most cost:** waiting on the release rebuild and the `check.gate` recount (two background runs). I also started a useless placeholder `sleep` that hit its limit.
2. **Looked up:** how `perfgate.nika` judges a compile row (release recount, rate tolerance against count), and that the SIGKILL was a cgroup OOM kill (`dmesg`).
3. **Checks:** the release build and `perfgate --only check.gate` were both needed. The placeholder wait was wasted.
4. **One change:** add to `qa.md`: "A step that ends in SIGKILL: check `dmesg` for an OOM kill, then rebuild with `CARGO_BUILD_JOBS=2` and rerun only that step."
5. **Missing from the input:**
   - `knowledge: CI and caches | A perfgate "Perf: error build" with signal 9 is the cgroup OOM killer when lanes run checks at once, not a defect in a commit.`
6. **Trap:**
   - `Fact: Core | When other lanes' checks run on the machine, build release with CARGO_BUILD_JOBS=2, or rustc can be OOM-killed (3.8 GB rss, 2026-12-24, a7236c117f).`
7. **Work area:**
   - `Fact: CI and caches | check.gate on x86 callgrind, release build: 1118809590 against baseline 1062689445, per token +1.67 % of a 2 % tolerance (2026-12-24, a7236c117f).`
   - `Fact: CI and caches | Measure one row with: target/fast/nikaia run scripts/perfgate.nika -- --only check.gate (2026-12-24, a7236c117f).`
