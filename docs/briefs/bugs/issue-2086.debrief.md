1. **Most cost:** finding why SharedMemory-PT-000020-RF-00 was slow. The probe was already fixed, so I traced and ran callgrind from scratch, rebuilding an instrumented scratch rod several times. A run interruption also lost one instrumented binary. Then one 402-file comparison ran on a scratch rod built at opt-level 0, which showed 31 false timeouts and had to be rerun.
2. **Looked up:**
   - how to build a rod from a scratch copy of `packages/logic` (the manifest, `NIKAIA_CAP_LINTS`);
   - that the opt-level 3 table lives only in `scripts/solver.nika`'s `solver_manifest`;
   - that solver_regress has a step budget, not a time limit;
   - that `target/fast/nikaia` was older than HEAD.
3. **Checks:**
   - Useful: callgrind at `new:steps=58000`; old against new rod on 402 files (answers the same); solver_regress `--bless`, then again on HEAD's `sv_elim.nika` (timed out after 300 s); the logic package's 53 tests; pre-push.
   - Wasted: the first 402-file run at opt-level 0, and the timed step sweeps (4.7 s vs 40 s under load).
4. **One change:** the brief should say "a scratch rod: use `scripts/solver.nika run` on the tree, or put `[build.x86_64-linux] opt-level = 3` in its manifest", plus the path of a binary built from HEAD.
5. **What the issue lacked:**
   - `wrong I7`: its traced cause (bounds carrying the literals they assume) was already fixed by dd6a788ff under #2012, and the probe passes on develop.
   - `broke I5`: it gave one probe for 15 files with separate causes; the 14 others had no probe and no cost figure.
   - `rules-gap`: no rule asks an issue that lists many files to split them by cause, or to give each file's develop time.
6. Traps the next builder will meet:
   - Fact: Core | `target/fast/nikaia` may be older than HEAD; use `$NIKAIA_OLD` (`target/bins/<sha>/nikaia`) until you build.
   - Fact: Lowering | A package build rewrites `nikaia.lock` with crate bumps that are not yours; restore it by name and commit only `nikaia.contracts`, `nikaia.derived` and `nikaia.proofs`.
7. For the next builder on the solver:
   - Fact: Solver rod | A scratch rod built from `packages/logic/rod/nikaia.toml` runs at opt-level 0 unless `[build.x86_64-linux] opt-level = 3` is added; that table comes only from `scripts/solver.nika` `solver_manifest` (#2004).
   - Fact: Solver rod | Measure with `valgrind --tool=callgrind ROD new:steps=58000 SharedMemory-PT-000020-RF-00.smt2`: 10,605,590,742 Ir on 0d9a57d2 before, 2,776,355,722 after 01ecefe6e (2026-11-21).
   - Fact: Solver rod | Still over 10 s on 01ecefe6e (2026-11-21): Referendum-1000-RF, RwMutex-r0010w0500-RC, RwMutex-r0010w1000-RF, RwMutex-r0500w0010-RC and -RF, SharedMemory-000050-RC and -RF; none traced yet.
