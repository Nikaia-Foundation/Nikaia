Counted on 2026-12-07 at commit `d032d088e` with Nikaia 0.0.1676 and rustc 1.100.1: each program's instructions with overflow checks off, at `x86-64-v3`, divided by those of the Rust entry.

| problem | Nikaia, as first written | Nikaia, written for speed | Rust entry |
|---|---:|---:|---:|
| n-body | 1.43 | 1.26 | 1.00 |
| spectral-norm | 1.42 | 0.81 | 1.00 |
| fannkuch-redux | 5.92 | 1.39 | 1.00 |
| binary-trees | 3.34 | none | 1.00 |
| fasta | 2.70 | 0.77 | 1.00 |
| k-nucleotide | 2.66 | 0.98 | 1.00 |
| reverse-complement | 20.79 | 4.18 | 1.00 |
| json-small | 1.20 | none | 1.00 |
| json-large | 0.62 | none | 1.00 |
| json-deep | 0.49 | none | 1.00 |

The yaml package against the Rust YAML libraries. Counted on 2026-12-07 at commit `d032d088e` with Nikaia 0.0.1676 and rustc 1.100.1 (`benches/yaml/bench.nika -- 1`, the large input 1 MB): millions of instructions and of mispredicted branches, the Rust programs with overflow checks off; the last column is the instructions with checks off over those of the fastest Rust program of the row's input.

| input | program | instructions (M), checks on | mispredicted (M), on | instructions (M), checks off | mispredicted (M), off | off / fastest Rust |
|---|---|---:|---:|---:|---:|---:|
| small | yaml::events | 0.7 | 0.0 | 0.6 | 0.0 | 1.10 |
| small | unsafe-libyaml |  |  | 0.6 | 0.0 | 1.10 |
| small | saphyr-parser |  |  | 0.6 | 0.0 | 1.00 |
| large | yaml::events | 288.1 | 2.0 | 235.1 | 1.5 | 0.77 |
| large | unsafe-libyaml |  |  | 355.6 | 2.4 | 1.17 |
| large | saphyr-parser |  |  | 304.9 | 2.1 | 1.00 |
| deep | yaml::events | 8.8 | 0.0 | 7.5 | 0.0 | 0.83 |
| deep | unsafe-libyaml |  |  | 20.6 | 0.0 | 2.29 |
| deep | saphyr-parser |  |  | 9.0 | 0.0 | 1.00 |
| scalars | yaml::events | 10.5 | 0.0 | 9.5 | 0.0 | 0.59 |
| scalars | unsafe-libyaml |  |  | 38.1 | 0.0 | 2.34 |
| scalars | saphyr-parser |  |  | 16.3 | 0.0 | 1.00 |
| suite | yaml::events | 6.1 | 0.1 | 5.3 | 0.1 | 1.00 |
| suite | unsafe-libyaml |  |  | 6.5 | 0.1 | 1.23 |
| suite | saphyr-parser |  |  | 5.3 | 0.1 | 1.00 |
| small | yaml::load | 0.8 | 0.0 | 0.7 | 0.0 | 1.12 |
| small | serde_yaml::Value |  |  | 0.8 | 0.0 | 1.21 |
| small | saphyr::Yaml |  |  | 0.7 | 0.0 | 1.00 |
| large | yaml::load | 429.3 | 3.3 | 395.6 | 2.7 | 0.97 |
| large | serde_yaml::Value |  |  | 579.8 | 3.7 | 1.43 |
| large | saphyr::Yaml |  |  | 406.4 | 3.2 | 1.00 |
| deep | yaml::load | 10.3 | 0.0 | 9.5 | 0.0 | 0.72 |
| deep | serde_yaml::Value |  |  | 26.0 | 0.0 | 1.99 |
| deep | saphyr::Yaml |  |  | 13.1 | 0.0 | 1.00 |
| scalars | yaml::load | 11.7 | 0.1 | 10.4 | 0.1 | 0.68 |
| scalars | serde_yaml::Value |  |  | 37.3 | 0.0 | 2.44 |
| scalars | saphyr::Yaml |  |  | 15.3 | 0.0 | 1.00 |
| suite | yaml::load | 6.4 | 0.1 | 5.9 | 0.1 | 1.02 |
| suite | serde_yaml::Value |  |  | 8.6 | 0.1 | 1.47 |
| suite | saphyr::Yaml |  |  | 5.8 | 0.1 | 1.00 |
| large | nikaia_yaml::from_str | 396.2 | 3.5 | 363.7 | 2.9 | 0.89 |
| large | serde_yaml::from_str |  |  | 410.7 | 2.7 | 1.00 |

Our solver against z3 and cvc5. Counted on 2026-12-07 at commit `d032d088e` with Nikaia 0.0.1676 against z3 4.15.4 and cvc5 1.4.2 (`scripts/solver.nika -- compare --instructions --tsv --files tests/solver/sample`, the 50-file sample, callgrind): per SMT-LIB logic the median millions of instructions over the files all three solve, ours divided by z3's and by cvc5's, and the files each answered wrongly.

| logic | ours (M) | z3 (M) | cvc5 (M) | ours ÷ z3 | ours ÷ cvc5 | wrong answers |
|---|---:|---:|---:|---:|---:|---|
| QF_LIA | 7.1 | 24.4 | 50.2 | 0.29 | 0.14 | none |
| QF_LRA | 1.0 | 9.0 | 17.5 | 0.11 | 0.06 | none |
| all | 2.1 | 14.2 | 18.8 | 0.15 | 0.11 | none |
