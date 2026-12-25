1. **Most cost:** working out how `tools/bench-history.nika` (2,500 lines) and `scripts/perfgate.nika` handle a new suite (`is_rust`, `points`, `lines_of`, table sections; `nikaia`/`build` line order, `{work}` paths). Smaller costs: the doubled perf-gate counts, `--baseline` refusing a scratch path, and the vendored file failing the fmt guard.
2. **Looked up:** that `fmt_holds_over_std…` formats every `.nika` under `benches/`; that perfgate sums every callgrind file and a missing `perf-aarch64` count is red; game.nika's build/count pattern; that `trust=` keys go straight into `[trust]`.
3. **Checks:** `check`/`fmt` on each `.nika`, one full driver run (68 s), `--tsv` by hand, a scoped perfgate `--bless`, the touched tests, pre-push per commit. The only wasted one was the first perfgate run, refused for a scratch-pad baseline path.
4. **One change:** for a new bench suite, the brief names the four places it must be wired: perf.baseline (`on <basis>`, the arm rule), the bench-history predicates, the workflow step, and the fmt guard over `benches/`.
5. **What the issue lacked:**
   - rules-gap: it did not say whether vendored third-party `.nika` stays as upstream wrote it or is reformatted.
   - wrong I5: its figure of 2,250 Ir/record predates 0be888f39; HEAD gives 882.
   - knowledge: Measuring | perfgate's callgrind counts are twice the real instruction count (summary + totals).
6. Fact: Measuring | `scripts/perfgate.nika` sums both `summary:` and `totals:` of each callgrind file, so its x86 counts are twice what callgrind reports.
   Fact: Scripts | `perfgate.nika --baseline FILE` takes only a relative path below the checkout; put a scratch baseline under `target/`.
   Fact: Scripts | A new perf.baseline row without a `count perf-aarch64` line is red on the arm runner; prefix it `on callgrind-x86_64` until that runner records it.
   Fact: Core | `fmt_holds_over_std_the_examples_and_the_packages` formats every `.nika` under `benches/`, so vendored code needs a `leave` prefix there.
7. Fact: Measuring | VCF bench: `nikaia run benches/vcf/vcf.nika [-- --tsv]` (work dir `target/vcf-bench`); 100,000 records, 2026-12-19 at 7d567713f: nikaia-vcf 88.2M Ir, Rust 98.5M, bcftools 1,120M.
   Fact: Measuring | bcftools/htslib 1.16 build from a GitHub clone in about 20 s with `./configure --disable-libcurl --disable-gcs --disable-s3 --disable-bz2 --disable-lzma` (2026-12-19).
