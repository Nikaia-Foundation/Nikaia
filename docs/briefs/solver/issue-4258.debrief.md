**State when the run ended:** three commits are made locally, d8ae7726, 3703d040 and e1da614d (items 1–3). Item D is in the working tree but not committed and not checked by Carcara as a whole: list reads, the least-`i64` read fix, and quotients. List reads and the `i64` fix were checked: the tool gave invalid 0 on 50,548 exported certificates, and the test fails without the `i64` fix. The quotient export was not checked by Carcara yet: my script cut the wrong part of the test output. Items 4 (the CI job) and 5 (the docs row) are not done.

1. **Most cost:** the dumps. Two package builds (a plain one and one with `--bounds`, 3m37s) produced 217k files. Tool runs took 2.5 to 9 minutes each. Then finding out why each group of scripts would not read: the least `i64`, then `div`.
2. **Looked up:** which Alethe rules Carcara 1.2.0 accepts (`div_intro`, `ite_intro`, the sign rules of `la_generic`, read from Carcara's source); the install name (`carcara`); that the reader rejects forms the writer writes.
3. **Checks:** useful were the hand-written `.alethe` probes on one tiny script and the pin test of `packages/logic` (`nikaia test --filter`). Wasted: the toy least-`i64` case that `lg_check` cannot prove, and one Internal compiler error (NK1343) from my own snippet.
4. **Change to builder.md:** a writer/reader round-trip check over a whole dump is a cheap first step. It would have shown at once the 476 least-`i64` scripts and the 212 quotients that did not read.
5. **Issue lacked:**
   - `wrong I7`: dump coverage is limited by the build setting (`--bounds` gives 49,251 R/S keys reached, against 13,996 for a plain build), not by `proofs_ask_as`.
   - `wrong I5`: the install name is `carcara`, not `carcara-cli`.
   - `knowledge: Lowering | the SMT-LIB reader does not read every form the writer writes (the least i64, the quotient's ite/div)`.
   - `rules-gap`: the CI step's settings (plain build plus `--bounds`) were not named.

6. Facts for the next builder:
   - `Fact: Core | Do not run nikaia fmt on packages/* files: it turns the whole file to tabs; pre-push checks only cargo fmt.`
   - `Fact: Lowering | Calling a mut method of an arena inside a match arm on a non-mut pattern binding gives NK1343 (an internal compiler error) instead of a plain error.`

7. Facts for the CI and certificates work area:
   - `Fact: Certificates (Carcara) | cargo install carcara --version 1.2.0 --locked; the tool runs as nikaia run --project tools/alethe -- DUMPDIR packages/logic/nikaia.proofs.`
   - `Fact: Certificates (Carcara) | 2026-12-20, on e1da614d plus the uncommitted reader fix: plain build plus --bounds dumps reach 50,760 of 50,966 R/S keys; tool result exported 50548, valid 50548, invalid 0, not exported 212 (all div, before the quotient export).`
   - `Fact: Certificates (Carcara) | a quotient is proved with div_intro on (div e k) and (div (- e) k), plus ite_intro on (<= q q) followed by ite1/ite2; la_generic multipliers are (k 1 1) or ((- k) 1 1), checked by hand on 2026-12-20.`
