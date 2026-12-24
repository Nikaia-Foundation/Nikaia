1. **Most cost:** building `develop`'s compiler (4 min 25 s) to get the other side of the `check.drive` output diff.
2. **Looked up:** what `perfgate.nika -- --digests` records (the output of `check --bounds benches/compile/drive.frozen`) and where the digest sits in `benches/perf.baseline`.
3. **Checks:** useful were the single project test, the output diff against `develop`, `--digests` and pre-push. The runs of the three `target/bins` binaries were wasted, since all gave the new digest.
4. **Best change:** have the QA brief say that a red digest is settled by diffing the output against `origin/develop`'s compiler, and that only the digest field is edited, never with `--bless`, which also writes counts.
5. **QA input:**
   - `rules-gap`: a red digest shows two hashes and no output diff.
6. Fact: Core | `it` test `project::a_second_project_links_the_std_the_first_one_built` failed once in the whole run and passed alone, suspected from cache pruning at `NIKAIA_CACHE_LIMIT=2G` (2026-12-24, 4a856f417e).
6. Fact: Core | A change that proves more in the bounds walk turns `perfgate.nika -- --digests` red for `check.drive`, so run it after any `bounds_*.nika` change (2026-12-24, b29e05e230).
7. Fact: Ledger and bounds proofs | Diff `NIKAIA_FRESH_WALKS=1 nikaia check --bounds benches/compile/drive.frozen` between the two compilers: it proved 362 of 434 indexes and 59 of 152 operations at 4a856f417e, against 358 and 59 at `origin/develop` 9d6be494d5 (2026-12-24).
7. Fact: CI and caches | `check.drive`'s instruction count was not measured after the digest update b29e05e230 (2026-12-24), so CI is the first to count it.
