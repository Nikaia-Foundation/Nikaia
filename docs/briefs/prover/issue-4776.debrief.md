1. **Most time:** two build cycles, 11.5 and 18 minutes. The first was wasted: `lower-std` refused `read.std_receivers = ….collect()` (NK1105), and my script went on building instead of stopping there. The corpus walk count took 13 minutes on the old binary, then ran again on the new one. Most turns went into finding whether that `collect()` refusal was a defect or undecided.
2. **Looked up:** ADR-collections-v4 D35 (where `collect()` builds a map), how a compiler file's `test` blocks are run, and how to count second walks (`NIKAIA_WORK_LOG` with `scripts/ledgers.nika`).
3. **Checks:** `lower-std` fixpoint, `nikaia test --std`, 9 `tests/compiler` programs, corpus walk count old and new, callgrind of `check scripts/gate.nika`, clippy, fmt, pre-push. Wasted: `cargo test -p nikaia-compiler --lib` (0 tests run) and a second clippy run, because my filter had hidden the first one's result. The new test was not run against the unfixed compiler, since its function is new.
4. **One change:** make the cycle command in `builder.md` stop when the first `lower-std` reports an error. It is chained with `;`, so a refusal still costs the whole build.
5. **The issue lacked:**
   - `rules-gap`: a fact added to the D16 question can make the lowering walk a file twice (as in #3971), and the issue named neither that risk nor a check for it.
   - `knowledge: Tests and the gate | The test blocks of a compiler .nika run with nikaia test --std --filter FILE, not with cargo test.`
6. **Traps:**
   - `Fact: Tests and the gate | cargo test -p nikaia-compiler --lib runs 0 tests and still says ok (the crate has test = false); run target/fast/nikaia test --std --filter FILE.`
   - `Fact: Syntax gaps of tools/*.nika | collect() builds a map or set in a let, a struct field or a result (ADR-collections-v4 D35), but x = ….collect() into a map is NK1105.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | The checker facts a walk reads are the fields of BpFacts in bounds_proven.nika; bp_context takes it and bp_facts_text is the text hashed for the D19 key and the D16 question, so a new fact is added there (2026-12-23, b84a53ca).`
   - `Fact: Ledger and bounds proofs | To see whether a change makes second walks, run scripts/ledgers.nika -- --check --exe BIN with NIKAIA_WORK_LOG=FILE on the old and new binary and compare per file: 709 lines, 187,503 walks, 356,092 asks, 13 minutes beside a build (2026-12-23, 53bfda55aa).`
   - `Fact: Ledger and bounds proofs | callgrind of nikaia check scripts/gate.nika, NIKAIA_NO_CACHE=1 and an empty XDG_CACHE_HOME: 1,066,179,483 Ir at 53bfda55aa, 1,066,361,256 at b84a53ca (2026-12-23).`
