1. **What cost the most:** two NK1245 rounds after I wrote `parse`. The first time I thought the compiler only needed rebuilding, so I ran a full build-and-lower cycle for nothing. Only then did I find that the checker takes std's signatures from `std.contracts`.
2. **What I looked up:** that `std.contracts` holds a hand-kept entry for each std function, even for std modules written in Nikaia, and that the `it` test `contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources` checks those entries against the source. I also looked up how `text::parse_i64` is written so `parse` would read text the same way.
3. **Checks:**
   - Useful: `lower-std`, the ledger test, one compiler rebuild after the ledger edit, `nikaia test --filter bigint_parse` and then `--filter bigint`, the probe, and pre-push.
   - Wasted: the first background build-and-lower cycle, run before the ledger entry existed.
4. **One change:** builder-facts *Core* should say that a new public std function needs its `std.contracts` entry before the compiler build.
5. **What the issue lacked:**
   - `rules-gap`: the *To build* named only `bigint.nika` and its lowered `.rs`. It did not name `std.contracts`, the entry it needs or the compiler rebuild.
   - `knowledge: Core | A new pub fn in a std .nika module is invisible to programs (NK1245) until std.contracts has its entry and the compiler is rebuilt; it_contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources checks the entry.`
6. **Traps:**
   - `Fact: Core | A new or changed pub std function needs its hand-written entry in crates/nikaia-std/std.contracts (signature, sync, panics, views) and a rebuild of target/fast/nikaia, since the compiler embeds that ledger, not the .nika signatures.`
   - `Fact: Tests and the gate | A test helper that takes a bigint::BigInt by value keeps it (NK2105 on reuse); declare it `ref bigint::BigInt`.`
7. **This work area:**
   - `Fact: std bigint | Source crates/nikaia-std/src/bigint.nika, lowered output bigint.rs, ledger entries [fn."bigint::BigInt::*"] in std.contracts, tests tests/compiler/tests/bigint_*.nika; on 2026-12-06 at commit 004ac7e8, nikaia test --filter bigint ran 11 programs, all green.`
