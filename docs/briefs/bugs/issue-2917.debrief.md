1. **Most turns:** finding out why `proven_taken` missed `LEDGER_PROOFS`. Callgrind showed `proven_asked` called twice, but neither hash says why the keys differ. I had to add temporary `eprintln` and dump code to `bounds.rs` (since reverted), rebuild, and compare the digests by hand. A cold std cache also gave one slow first timing (23 s).
2. **Looked up myself:** ADR-270 D19 (the book still walks and asks every key, by design), ADR-361 D16 (the lowering reuses the ledger's proof), and the call chain `panics.rs` `prove` → `proven_for_lowering`, then `emit/mod.rs:936` → `proven_taken`. Also the order inside `ledger_infer_package` (panics before throws, defaults last), and that `NIKAIA_WORK_LOG` counts walks and asks.
3. **Checks that paid:** callgrind with and without the book, `--tree=caller`, `NIKAIA_WORK_LOG`, and the digest dump. **Wasted:** the timing runs with `time` (callgrind already gave the figures), and one rebuild only to add more debug output.
4. **One change:** a perf issue about proofs should state ADR-361 D16's criterion (one proof per unit) and point to `question_of` as the first thing to compare. A ready-made "dump `question_of` parts per unit" switch would have saved about 15 turns.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the walk re-deriving and hashing each key. That runs the same with and without the book (1065 walks, 3220 asks both times), as ADR-270 D19 designs it.
   - `broke I7`: it named no check that splits the book-alone cost from the second proof.
   - `knowledge: Ledger and bounds proofs | proven_asked runs twice when question_of differs between infer_panics and emit.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | question_of hashes CheckFacts.whole_fields/whole_types and the signature's config defaults; infer_panics runs before infer_throws and before ledger_evaluate_defaults, so a bare-throws catch or a computed default makes the key differ at emit.`
   - `Fact: Ledger and bounds proofs | bounds_matched.nika:327 reads option.default, so a config default cannot simply be left out of the key.`
   - `Fact: Core | /usr/bin/time is missing; use the bash time keyword or callgrind.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | measure: valgrind --tool=callgrind nikaia check benches/lowering/src/main.nika, on a copy without target/; 6,622,650,060 Ir with the book (2026-12-02, b273640f4).`
   - `Fact: Ledger and bounds proofs | same run: proven_for_lowering 1.73 G, proven_taken 1.04 G (15.7 %), proofs_ask_as 878 M, proofs_normal 466 M; without the book about 8.3 G (2026-12-02, b273640f4).`
   - `Fact: Ledger and bounds proofs | key files: crates/nikaia/src/bounds.rs (question_of, ledger_digest, proven_taken), contracts/panics.rs, emit/mod.rs:936, ledger_items.nika ledger_infer_package.`
