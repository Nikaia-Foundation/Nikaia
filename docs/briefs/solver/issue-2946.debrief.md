1. **Most time:** the build cycles. Each `lower-std --bounds` took about 5½ minutes, and I ran 5 full cycles. Two of them were lost to my own mistake: a step-arity guard that refused `enumerate` left the new binary unable to lower std. Finding why the `args` guards still failed took a 5-minute `--bounds-trace` and three probes.
2. **Looked up:** how `derived_waves` handles a cycle of files, that `changing_methods` forgets every argument of a call, that `EmitRefused` exists, and that the lowered digest makes it impossible to split lowered files across commits.
3. **Checks:** the HEAD measurement, wave debug output, measuring after each cycle, a bounds trace, probes, the 299 `.bounds` tests, the work gate, clippy and pre-push. Wasted: one cycle on the bad guard, a cycle with the boolean-flag version of the text test (it had no exclusivity between literals), and the two-commit pre-push attempt.
4. **Change that would have saved most:** builder.md should say "a lowered-digest test ties every `lowered/*.rs` to one commit; never split lowered files across commits". It should also say "before a cycle, probe every new emitter guard against all step names (`enumerate`, `rev`, `cloned`)".
5. **What the issue lacked:**
   - wrong I7: the suspected prover commits were not the cause; a file cycle in `derived_waves` was.
   - broke I5: per-file ratios measured while other work adds sites in the same file cannot be met; the target should be the sites listed.
   - `knowledge: Prover | a method of another file that takes any parameter mut made the walk forget every argument of the call`.
6. Traps the next builder will meet:
   - `Fact: Prover | a cycle among a package's candidate-calling files is cut file by file (derived_cycle_cut); --bounds shows "whose calls the derivation does not gather" for the cut files.`
   - `Fact: Core | $NIKAIA_OLD can be a binary the driver built from your uncommitted working tree after a merge; check it with a probe of your change before using it as "before".`
   - `Fact: Lowering | an emitter change that throws on a shape std uses leaves the new binary unable to lower std; recover with one $NIKAIA_OLD lower-std.`
7. For the next builder in this area:
   - `Fact: Ledger and bounds proofs | measure with target/fast/nikaia lower-std --bounds --asserts > R (5m27s) and proved.nika on a copy under target/; 2026-12-15 at 1e6eccfd: 4342/5344 indexes, 2016/2985 operations.`
   - `Fact: Ledger and bounds proofs | text-literal guards are bounding_literal_test in bounds_walk.nika: literals of at most 10 letters, digits or _ only.`
