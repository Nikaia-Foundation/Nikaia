# VCF: nikaia-vcf against bcftools and a Rust control

[nikaia-vcf](https://github.com/SiliconScaffolding/nikaia-vcf), by Silicon
Scaffolding, is the first bioinformatics program written in Nikaia by others:
a VCF reader whose `--stats` prints the nine numbers of the `SN` section of
`bcftools stats`, and matches bcftools 1.16 on all nine over a whole genome
(NIST GIAB HG002, 4,048,342 records). This bench counts it against that
oracle and against the same algorithm in Rust (#4145):

| program | what it is |
|---|---|
| [`nikaia-vcf/`](nikaia-vcf) | nikaia-vcf, vendored at commit `6ae1b20ca9fce7d4837c4284eb8a42890de4930f` (2026-12-19) with its Apache 2.0 [`LICENSE`](nikaia-vcf/LICENSE); `src/main.nika` and `nikaia.toml` unchanged. `io::byte_lines` over standard input, REF and ALT found by counting tabs, each ALT typed after trimming what it shares with REF |
| [`control.rs`](control.rs) | the same algorithm in plain Rust, line for line: a `BufReader` over standard input, `read_until(b'\n')` into one reused buffer, no crate |
| `bcftools stats` 1.16 | htslib and bcftools 1.16, the version nikaia-vcf's counting rules were pinned against, cloned from GitHub by the driver and built with their own flags (`-g -O2`), without curl, bzip2 and lzma. It parses every column and computes every section of its report, not only the nine numbers: it is the tool a user runs today, not a like-for-like program |

## The method

`nikaia run benches/vcf/vcf.nika` writes the input, builds the three
programs, checks that they print the same nine counts byte for byte
(bcftools' taken from its `SN` lines), counts each run with callgrind
(instructions and mispredicted branches, `--branch-sim=yes`, the whole
process) and prints the table; `--records N` sets the input's size, `--tsv`
prints the rows of the daily history instead (`tools/bench-history.nika`,
suite `vcf`). Counts, never a clock ([docs/measuring.md](../../docs/measuring.md)).

* **The input** is written by the driver from a fixed seed, so the project
  trusts its standard input (ADR-trust-v1 D1): a GIAB-like VCF of one sample
  (`HG002`), GIAB's header (22 contigs, its INFO and FORMAT lines), records
  spread over chromosomes 1 to 22 with GIAB's INFO and
  `GT:PS:DP:ADALL:AD:GQ` columns, about 394 bytes a record, in GIAB's shares:
  of 10,000 records 8,530 SNPs, 1,320 indels, 148 multiallelic sites (3 of
  them only SNPs) and 2 others. 100,000 records by default, 39 MB.
* **nikaia-vcf** is built as a project of its own with
  `[build.x86_64-linux] opt-level = 3`, `codegen-units = 1`,
  `incremental = false`, and a `runtime.toml` with `io-method = "blocking"`
  (valgrind 3.22 does not block in the executor's `io_uring_enter` wait,
  #1874), as `benches/game/game.nika` builds its programs. Nikaia's default
  build, with no `[build]` table, is at opt-level 0.
* **The control** is built by `rustc --edition 2021 -C opt-level=3 -C
  codegen-units=1`.
* **bcftools** is built where it can be (network, a C compiler, autotools,
  zlib); else the run says so and compares and counts the other two.

The performance gate counts the three on 100,000 records too
(`benches/perf.baseline`, rows `vcf.nikaia`, `vcf.rust`, `vcf.bcftools`, 1 %).

## The figures

2026-12-19, commit `7d567713f`, rustc 1.97.0, valgrind 3.22.0, 100,000
records:

| program | instructions | per record | mispredicted | per record | vs. Rust | vs. bcftools |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| nikaia-vcf (Nikaia) | 88189535 | 882 | 807566 | 8.08 | 0.89 | 0.08 |
| the same algorithm in Rust | 98543159 | 985 | 1138919 | 11.39 | 1.00 | 0.09 |
| bcftools stats 1.16 (C) | 1120312852 | 11203 | 8097988 | 80.98 | 11.37 | 1.00 |

Before `io::byte_lines` handed out views of a reused buffer (#4143), the same
program counted 2,250 instructions a record against the control's 988
(2026-12-19, 300,000 records). The daily figures are on the
[performance page](https://nikaia-lang.org/research/performance/).

Silicon Scaffolding measured nikaia-vcf about 36 % slower than bcftools in
wall time on the whole HG002 genome with Nikaia's default build
(opt-level 0, [their results](https://github.com/SiliconScaffolding/nikaia-vcf/blob/main/bench/RESULTS_2026-12-19.md)).
