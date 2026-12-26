1. **What cost the most:** tracing how a proven fact travels from the checker through the walk to the emitter. That covers `CheckFacts`, `BoundsContext`, `proven.arithmetic`/`nonnegative`, `bounds.rs` and `emit_contracts`. In the end I needed none of it, because the emitter already had `never_negative`. Two more cycles went to clippy's `unused_parens` in `runtime/lowered` and to `nikaia fmt` reflowing old code.
2. **What I looked up that the brief could have given:**
   - the emitter's `EmitWalk::never_negative` (`emit_exprs.nika`);
   - the binary emission site (`emit_core_flow.nika`, not "emit_core_ops");
   - that the probe file `main.nika` is gone and the program is now `speed.nika`;
   - which shapes D11 derives from callers.
3. **Checks run:**
   - Useful: probes on `nikaia lower`/`check --bounds`, three lower-std cycles, the test in both settings, clippy, pre-push and expectations.
   - Wasted: the first cycle with an `as i64`-ending emission, which clippy then refused.
   - Cost me nothing new: the test run on `$NIKAIA_OLD`, which cannot fail for an output-identical optimisation.
4. **One change that would have saved the most:** builder.md should say that runtime `lowered/` is not covered by `#[allow(unused_parens)]` and that clippy checks emitted std code. It should also say to look for an existing emitter predicate before plumbing a new walk fact.
5. **What the issue lacked:**
   - `wrong I3`: its probe path `benches/game/spectral-norm/main.nika` no longer exists (deleted by b78aa57ed).
   - `wrong I7`: the suspected file "emit_core_ops" is no file; the emission is in `emit_core_flow.nika`.
   - `rules-gap`: the decision assumed the walk proves `den`'s dividend non-negative; nothing checked that a D11 claim exists for parameters read as a dividend. It does not.
   - `rules-gap`: no rule says how to test an output-identical optimisation, since no sidecar pins the lowered text.
6. **Traps the next builder will meet:**
   - Fact: Lowering | Emitted std code in `runtime/lowered` fails clippy on `unused_parens` (e.g. parentheses around a function argument); end an emitted cast with a method like `.cast_signed()` rather than `(… as T)`.
   - Fact: Lowering | The emitter's `EmitWalk::never_negative` (emit_exprs.nika) already knows walk-proven non-negative locals and their sums and products; reuse it before adding a new fact to the walk.
   - Fact: Core | `nikaia fmt` on a changed compiler `.nika` may reflow untouched code, so re-run lower-std after formatting.
7. **For the next builder in this area (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | `nikaia check --bounds benches/game/spectral-norm/speed.nika` on 2026-12-12, f06185fc: 8 indexes, 7 proved; 18 operations, 0 proved; `den`'s parameters are unbounded under ADR-prover-found-facts-v1 D11.
   - Fact: Ledger and bounds proofs | A signed `/`/`%` by a positive literal is in `CheckFacts.constant_divisions`, not in `divisions` or `arithmetic`, since f06185fc.
