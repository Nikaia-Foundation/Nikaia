1. **Most cost:** the two cold lower-std measurements, about 110 s each plus the copy setup, and the re-instrumentation. lower-std overwrote my temporary logger in lowered `ty.rs`, so I had to add it again for the after run.
2. **Looked up:** where `PackageFacts` and `CheckWorld` hold `own_methods` and `library_methods`, and that the `EmitContractsHost` trait is implemented by `ContractsHost` in `emit/mod.rs`. I also had to find how to run a cold lower-std on a scratch copy (`git archive`, `NIKAIA_LOWER_CACHE_SALT`, `--sysroot`).
3. **Checks run:** cargo check, then the lower-std/build/fixpoint cycle, two cold lower-std runs with `diff -rq`, `_keep` with both settings (266 passed), `--lib` unit tests for `check::`, `emit::` and `sysroot::`, clippy, fmt and pre-push. Wasted: the first after-measurement attempt, made before I had re-applied the logger.
4. **Change that would save most:** builder.md should say that lower-std rewrites any hand edit in `lowered/`. A temporary instrument belongs in a `.rs` caller, or has to be applied after the cycle.
5. **What the issue lacked:**
   - `wrong I7`: the suspected sites (`keeps_infer`, tether) were not the cost. 1.34 s of 1.67 s sat in `emit/mod.rs` `ContractsHost::buffer_plans`.
   - `broke I7`: the issue had no settling check, such as a per-site count, to confirm the suspicion.
6. **Traps:**
   - Fact: Lowering | lower-std rewrites every file in `lowered/`, so an instrument added by hand to a lowered file is lost at the next lower-std and must be re-applied after it.
   - Fact: Core | `tar` refuses `--exclude` written after the path arguments; write the excludes first.
7. **For the next builder in this area:**
   - Fact: Lowering performance | cold measure (run 2026-12-20, commit 9da8c18b): `git archive HEAD` into a copy, then `NIKAIA_LOWER_CACHE_SALT=x target/fast/nikaia lower-std --sysroot COPY/crates`; a `#[track_caller]` logger in `method_index` gives the per-site counts.
   - Fact: Lowering performance | `method_index` on a cold lower-std (2026-12-20): 1290 calls / 1.89 s before 9da8c18b, 230 / 0.10 s after; the largest ledger is the compiler package's own, 12022 functions.
   - Fact: Lowering performance | wall time of a cold lower-std (2026-12-20, 9da8c18b): 110.9 s before, 108.8 s after.
