# VCF: nikaia-vcf against bcftools and a Rust control

[nikaia-vcf](https://github.com/SiliconScaffolding/nikaia-vcf), by Silicon
Scaffolding, is the first bioinformatics program written in Nikaia by others:
a VCF reader whose `--stats` prints the nine numbers of the `SN` section of
`bcftools stats`, and matches bcftools 1.16 on all nine over a whole genome
(NIST GIAB HG002, 4,048,342 records). This bench counts it against that
oracle and against the same algorithm in Rust (#4145):

| program | what it is |
|---|---|
| [`nikaia-vcf/`](nikaia-vcf) | nikaia-vcf, vendored at commit `6ae1b20ca9fce7d4837c4284eb8a42890de4930f` (2026-12-19) with its Apache 2.0 [`LICENSE`](nikaia-vcf/LICENSE); `nikaia.toml` unchanged, `src/main.nika` with one line added, the `let _ = stats` that says the option is accepted and not used (`NK1430`). `io::byte_lines` over standard input, REF and ALT found by counting tabs, each ALT typed after trimming what it shares with REF |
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
  codegen-units=1 -C target-feature=+crt-static`: glibc linked statically, as
  a Nikaia program links it (ADR-static-link-v1).
* **bcftools** is built where it can be (network, a C compiler, autotools,
  zlib); else the run says so and compares and counts the other two.

`--giab` runs them on the real genome instead (#4275, below).

The performance gate counts the three on 100,000 records too
(`benches/perf.baseline`, rows `vcf.nikaia`, `vcf.rust`, `vcf.bcftools`, 1 %).

## The figures

2026-12-22, commit `10d49ea8e3`, rustc 1.100.1, valgrind 3.22.0, 100,000
records:

| program | instructions | per record | mispredicted | per record | vs. Rust | vs. bcftools |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| nikaia-vcf (Nikaia) | 59735535 | 597 | 694477 | 6.94 | 0.62 | 0.05 |
| the same algorithm in Rust | 96514282 | 965 | 1134966 | 11.35 | 1.00 | 0.09 |
| bcftools stats 1.16 (C) | 1120313567 | 11203 | 8098008 | 80.98 | 11.61 | 1.00 |

Before `io::byte_lines` handed out views of a reused buffer (#4143), the same
program counted 2,250 instructions a record against the control's 988
(2026-12-19, 300,000 records). The daily figures are on the
[performance page](https://nikaia-lang.org/research/performance/).

On 2026-12-19 Silicon Scaffolding measured nikaia-vcf about 36 % slower
than bcftools in wall time on the whole HG002 genome, with Nikaia's default
build (opt-level 0, [their results](https://github.com/SiliconScaffolding/nikaia-vcf/blob/main/bench/RESULTS_2026-12-19.md)).
That is their measurement, and it was taken before the change that lets
`io::byte_lines` hand out views of a reused buffer (#4143) reached
`develop` on 2026-12-20. The table under *The whole HG002 genome* below
counts the same file with the compiler from 2026-12-20 (`4d56137e6`): the
default build at 2,349 instructions a record, bcftools at 15,493. That table
counts instructions, not time; we have not measured wall time again, and
bcftools computes more than the nine counts nikaia-vcf prints.

## The whole HG002 genome

`nikaia run benches/vcf/vcf.nika -- --giab` runs the programs on the file
Silicon Scaffolding measured: NIST GIAB HG002 (NA24385), GRCh38, v4.2.1,
[`HG002_GRCh38_1_22_v4.2.1_benchmark.vcf.gz`](https://ftp-trace.ncbi.nlm.nih.gov/ReferenceSamples/giab/release/AshkenazimTrio/HG002_NA24385_son/NISTv4.2.1/GRCh38/HG002_GRCh38_1_22_v4.2.1_benchmark.vcf.gz),
156,252,944 bytes, 2,836,801,603 once decompressed, 4,048,342 records, one
sample. GIAB publishes no checksum for it (`NISTv4.2.1/md5.in` lists only
the README and the supplementary hifiasm VCFs), so the driver pins the one
taken on 2026-12-20, sha256
`adb4d4a50048aa13353a06b84fcfcbca09a5d17525efaa4cea44f8822e81175c`, and
stops on any other. It downloads the file once into `target/vcf-giab`
(never committed), decompresses it once, runs all programs natively on the
whole file, checks that each prints the nine counts of Silicon
Scaffolding's results (samples 1, records 4048342, no-ALTs 0, SNPs 3462358,
MNPs 0, indels 588048, others 43, multiallelic sites 47781, multiallelic SNP
sites 1153), and counts each with callgrind over the whole file, about eight
minutes for the four (`--prefix N` counts the header and the first N records
instead). It adds nikaia-vcf in Nikaia's default build (no `[build]` table,
opt-level 0), as Silicon Scaffolding built it. It needs the network, so it
is no `benches/perf.baseline` row.

2026-12-20, commit `4d56137e6`, rustc 1.100.1, valgrind 3.22.0, the whole
file:

| program | instructions | per record | mispredicted | per record | vs. Rust | vs. bcftools |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| nikaia-vcf (Nikaia), opt-level 3 | 2628194981 | 649 | 32420684 | 8.01 | 0.49 | 0.04 |
| nikaia-vcf, default build (opt-level 0) | 9511360456 | 2349 | 42590493 | 10.52 | 1.76 | 0.15 |
| the same algorithm in Rust | 5411611425 | 1337 | 45865085 | 11.33 | 1.00 | 0.09 |
| bcftools stats 1.16 (C) | 62722084683 | 15493 | 373923909 | 92.36 | 11.59 | 1.00 |

The real records differ from the synthetic ones: 706 bytes a record, of
which the counting reads the first 21 (up to ALT) and skips the rest to the
line end. nikaia-vcf finds the line end with `memchr`'s AVX2 search
(`io::byte_lines`); the Rust control's `read_until` uses `core::slice::memchr`,
which alone counts 59 % of its instructions here, so the control counts
twice nikaia-vcf's. On 200,000 of these records with the INFO column
replaced by `.` (140.5 MB down to 16.2 MB) nikaia-vcf counts 15 % fewer
instructions: its cost is the walk over the first columns of each record,
about 400 instructions and 6 mispredicted branches a record, not the bytes.

**The same counts as a grammar.** The column walk can also be written as a
`@stream` grammar over standard input (#4281): `until("\t")` jumps to each
tab with `memchr` instead of testing every byte. On the header and the
first 200,000 HG002 records (140,516,815 bytes), opt-level 3, the same nine
counts:

```nika
grammar Vcf {
    @stream entry rule lines -> i64 = L*
    rule L -> i64 = h:H -> { h } | r:R -> { r }
    rule H -> i64 = "#CHROM" b:bytes(until("\n")) "\n" -> { -1 - tabs(b) }
                  | "#" bytes(until("\n")) "\n" -> { -1 }
    rule R -> i64 = bytes(until("\t")) "\t" bytes(until("\t")) "\t" bytes(until("\t")) "\t"
                    r:bytes(until("\t")) "\t" a:bytes(until("\t")) bytes(until("\n")) "\n"
                    -> { classify(r, a) }
}
```

| program | instructions | per record | mispredicted | per record |
| :--- | ---: | ---: | ---: | ---: |
| nikaia-vcf, its hand-written loop over `io::byte_lines` | 130020577 | 650 | 1614 k | 8.07 |
| the grammar, winnow-grammar `da60154` | 218404583 | 1092 | 730 k | 3.65 |
| the grammar, winnow-grammar `e904654` | 167593219 | 838 | 473 k | 2.36 |
| the grammar called with `positions: winnow_grammar::Positions::Offsets`, winnow-grammar `43ff9cd` | 134648357 | 673 | 472 k | 2.36 |

`classify` is nikaia-vcf's `alt_type` over the ALTs. The grammar walks the
columns in 223 instructions a record where the loop takes about 400, and
mispredicts a third as often; the rest is the stream's line count for
error positions (`count_lines`, every byte once: 419 instructions a record
before winnow-grammar#87, 165 after) and a `memchr` per field. 2026-12-20,
the compiler built from commit `4d56137e6` with the pin moved to `e904654`.

A caller that needs no line number in an error names it at the call
([ADR-grammar-variants-v1](../../docs/specification/adr/adr-grammar-variants-v1.md),
#4412): `Vcf::lines(io::Stream::stdin(); positions:
winnow_grammar::Positions::Offsets)` reads the same stream without counting its
newlines, and an error names the byte offset and the column instead. The line
count's 165 instructions a record go, the same nine counts come out, and the
grammar is within 4 % of the hand-written loop. 2026-12-20, the compiler built
from commit `96d83623f` with #4412 and the pin at `43ff9cd`.

**Broken lines, as nikaia-vcf counts them.** The grammar above stops on a
line nikaia-vcf passes over. [`grammar.nika`](grammar.nika) counts exactly
what nikaia-vcf counts: a record of fewer than four columns is skipped, one
of exactly four counts with an empty ALT, empty lines pass, the last line
may lack its `\n`, and with CRLF the `\r` is not part of REF or ALT. Its
items are an `enum`, and `main` matches on them:

```nika
grammar Vcf {
    rule WS = "" -> { }
    @stream entry rule lines -> Line = L*
    rule L = not(eof) B -> { }
    rule B = "#C" n:count(F "\t") REST -> { emit Line::Samples(if n >= 9 { n - 8 } else { 0 }) }
           | "#" REST -> { }
           | F "\t" F "\t" F "\t" r:bytes(until("\t" | line_ending | eof))
             "\t" a:bytes(until("\t" | line_ending | eof)) REST
             -> { let (k, n) = classify(r, a); emit Line::Record { kinds: k, n_alt: n } }
           | F "\t" F "\t" F "\t" r:bytes(until("\t" | line_ending | eof)) "\r"? NL
             -> { let (k, n) = classify(r, r[0..<0]); emit Line::Record { kinds: k, n_alt: n } }
           | REST -> { }
    rule F = until("\t" | "\n" | eof) -> { }
    rule REST = until("\n" | eof) NL -> { }
    rule NL = ("\n" | eof) -> { }
}
```

`nikaia run --release grammar.nika < file.vcf` prints the same lines as
nikaia-vcf, on the 200,000 records above and on a file of every broken case.
On the same records it counts 176301815 instructions, 881 a record, and
474 k mispredicted branches, 2.37 a record; the loop, built the same day,
133872940 (669 a record) and 1,763 k (8.82): the grammar takes 1.32 times
its instructions and mispredicts 0.27 times as often. REF and ALT stop at
`line_ending`, which jumps with `memchr` to `"\n"` and steps back over a
`"\r"`; written as the literal `"\r\n"` in the set the search took `memmem`
and the grammar 235428949 instructions, and the columns nobody reads cost
more taken as `bytes`. With a rule `EOL = "\r"? ("\n" | eof)` inside `until`
the grammar tries the rule at every byte, 12.7 billion instructions. Of the
rest, a third is the generated item rule and a quarter the `memchr` scans.
Unlike `io::byte_lines`, the stream caps no line: one longer than the
reader's 16 MiB frame stops the parse.
2026-12-21, the compiler built from commit `4365ab17a`, the pin at `43ff9cd`.
With the pin at `0263007` (winnow-grammar#89: an item reads its columns
through `rt::fields`, one pass over the line's separators) the same
records count 158015710 instructions, 790 a record, 1.18 times the loop;
the output is unchanged. 2026-12-21, the compiler built from commit
`6f6b5a731` (#4532).
With the pin at `e3ae08f` (winnow-grammar#90: a stream step longer than one
block reads on until its window has doubled before it is parsed again) the
same records count 158212621 instructions, the same output; a `#CHROM` line
of 57 MiB read through `cat file |` takes 0.16 s against 0.12 s from the
file (25.8 s through the pipe before), one of 300 MiB 1.1 s against 0.97 s,
both with `item_cap: 512 * 1048576`. 2026-12-21 (#4538).

**Lines capped as nikaia-vcf caps them** (#4528,
[ADR-grammar-until-bound-v1](../../docs/specification/adr/adr-grammar-until-bound-v1.md)).
nikaia-vcf counts the first 256 MiB of a longer `#CHROM` line and takes no
record whose REF or ALT is longer. [`grammar.nika`](grammar.nika) says the same
with two bounds on `until`:

```nika
    rule B = "#C" h:bytes(until("\n" | eof; keep: CAP - 2)) => NL -> { emit Line::Samples(samples(h)) }
           | "#" REST -> { }
           | F "\t" F "\t" F "\t" r:bytes(until("\t" | line_ending | eof; max: CAP))
             "\t" a:bytes(until("\t" | line_ending | eof; max: CAP)) REST -> { ... }
```

`keep:` yields the first bytes of the field and drops the rest up to the
`"\n"` unread, so the stream holds no more than the head. `max:` makes a
longer field no match, and the line falls to the next alternative. A
`#CHROM` line of 300 MiB through `cat file |` counts 134217706 samples, the
same as nikaia-vcf, then reads the 100 records after it, at 527 MB peak RSS
(nikaia-vcf 515 MB;
258 MB in 0.34 s from the file since #4531, 2026-12-23). From the file itself, without the pipe, a line over
600 MiB reaches about 1 GB: still bounded, one window doubling higher. On the
200,000 records above the output is unchanged, at 151208864 instructions
against 149994821 without the bounds (+0.8 %, six instructions a record).
`keep:` costs nothing there. The cost is `max:`, a compare per field; at the
pin `40f67e9` LLVM kept the sink's `push` out of line beside it and the
bounds cost 3.8 %, until winnow-grammar #94 inlined it. Written as
`peek("#C") h:bytes(until(..; keep: CAP))`, the first alternative gave the
rule's byte dispatch no first byte and was tried on every record, about
39 instructions more each. With `"#C"` consumed, the head is `CAP - 2` bytes
after it. 2026-12-21, the pin at `f148143`.
