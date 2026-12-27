1. **Most cost:** two build cycles. The second was needed because I first wrote `out.strip_prefix(reference) ?? out`, which `lower-std` refuses with NK1185 (a view on one side of `??`, an owned `String` on the other). The facts already say to use `?? ""`, and I only applied that after a cycle.
2. **Looked up:** where the checker decides an argument is lent (`check_core_args_lent` in `check_core_args.nika`, `lends_in_own` in `lends.nika`), and where the emitter wraps cleanup types in `Cleaned` (`emit_core_ty_named` in `emit_core_types.nika`). The issue named only `check_core_call.nika`. Commit d90e57647 for #2589 had already moved the fix to `check_core_args.nika`.
3. **Checks:** the issue's probe on HEAD, neighbouring shapes (method call, static method, a non-sync caller), the fails-before run of each new test, `--filter cleanup` in both settings, the `lower-std` fixpoint by comparing `lowered.rs` checksums, clippy on `nikaia-std` with the `compiler` feature, pre-push. Wasted: one fails-before probe through `probe.nika` with `$NIKAIA_OLD`, which silently ran the new binary. The cycle's background wait cost nothing.
4. **Brief change:** for a Found filed from an earlier run, the brief should say: "if the probe passes on develop, probe the same defect at a method call, a static method and a `ref` parameter before closing it." That is how both real defects showed up.
5. **What the issue lacked:**
   - `wrong I7: the cause names check_core_call.nika, but the argument walk lives in check_core_args_other (check_core_args.nika), already fixed for free functions by d90e57647 (#2589)`
   - `broke I13: no note that #2867 duplicates #2589, filed the same day from the same run`
6. **Traps:**
   - Fact: Probes | `scripts/probe.nika` always runs `target/fast/nikaia`, whatever binary calls it, so a fails-before check must be `$NIKAIA_OLD test --filter NAME` in `tests/compiler`.
   - Fact: Lowering and lower-std | `check_core_args_lent` answers false for every method that takes a receiver; a rule about method arguments asks `lends_in_own(contract, at + 1, ...)`, as `check_core_call_on_given` does with its receiver offset.
   - Fact: Lowering and lower-std | A view of a `Cleanup` type must be written `&Cleaned<T>` (`emit_core_ty_named`), since callers lend the wrapper: `&Cleaned::new(..)`.
7. **Work area (cleanups that can pause and `sync`, ADR-297):**
   - Fact: Cleanups | The tests are `tests/compiler/tests/*cleanup*` (16 on 2026-12-01, HEAD 80dcaaaa8); run them with `nikaia test --both-settings --filter cleanup`.
