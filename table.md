Counted on 2026-12-06 at commit `c7b8cec8b` with Nikaia 0.0.1652 and rustc 1.100.1: each program's instructions with overflow checks off, at `x86-64-v3`, divided by those of the Rust entry.

| problem | Nikaia, as first written | Nikaia, written for speed | Rust entry |
|---|---:|---:|---:|
| n-body | 1.43 | 1.26 | 1.00 |
| spectral-norm | 1.42 | 0.81 | 1.00 |
| fannkuch-redux | 5.92 | 1.39 | 1.00 |
| binary-trees | 3.34 | none | 1.00 |
| fasta | 2.71 | 0.77 | 1.00 |
| k-nucleotide | 2.82 | 0.98 | 1.00 |
| reverse-complement | 20.79 | 4.17 | 1.00 |
| json-small | 1.19 | none | 1.00 |
| json-large | 0.62 | none | 1.00 |
| json-deep | 0.49 | none | 1.00 |
