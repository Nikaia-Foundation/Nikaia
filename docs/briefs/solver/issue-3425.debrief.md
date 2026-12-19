1. **Most turns:** checking whether the 2026-12-07 ruling's premise holds. I read `infer_package_with`/`InferHost` (`contracts/mod.rs`), `Parsed` (`parser/mod.rs`), `ledger_infer_package` and every caller of `infer_package*`, about 8 turns.
2. **Looked up:** #2788's ruling text and the earlier blocked report (with `gh api` and `docs/briefs/solver/issue-2788*`), ADR-369 D2, where `tr_expand` runs (`parser/mod.rs:918`), and that `Parsed` is Rust while Nikaia sees only `ParsedView`. The brief could have pointed at the earlier report and its debrief.
3. **Checks run:** the binary-freshness check, then the Ring probe with `run` and `check --bounds`, both needed. Nothing was wasted; there was no build, since the block was clear before any edit.
4. **Change that would save the most:** before a decision is relabelled `ready`, the supervisor checks its premise against the files the earlier blocked report names (here, where the units live). A ruling that names a place to run should name the function there.
5. **What the issue lacked:**
   - `wrong I7`: the ruling assumes a place where the units are Nikaia values; there is none, since every unit is a Rust-owned `Parsed` and the emitter lowers those same values.
   - `broke I9`: *To build* is the generic bug template, not the steps of decision (b).
   - `broke I11`: it names no files (`contracts/mod.rs` `infer_package_with`, `parser/mod.rs` `Parsed`, `ledger_items.nika`, `type_rules.nika` `tr_fails_changed`).
   - `rules-gap`: no rule makes a ruling that forbids Rust check that a Nikaia-side home for the step exists.
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | ledger_infer_package sees the units only as ref Vec[ParsedView] of Rust-owned Parsed, and the emitter lowers the callers' Parsed, so a tree rewrite after checking cannot be done in Nikaia alone.`
   - `Fact: Core | gh api repos/Nikaia-Foundation/Nikaia/issues/N/comments reads an open issue's comments too, which is where a supervisor ruling's full text lives.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | The Ring/swap_last probe on 2bb9b4c01 (2026-12-12): nikaia run gives NK1300 at the rule assert, and check --bounds reports line 31 self.slots[3] as checked.`
   - `Fact: Ledger and bounds proofs | The callers that own the units are sysroot.rs:307/486/696/883, migrate.rs:196/210/232, comptime_run.rs:210/577 and grammar_run.rs:354, all into contracts/mod.rs infer_package_with:775 (read 2026-12-12, 2bb9b4c01).`
