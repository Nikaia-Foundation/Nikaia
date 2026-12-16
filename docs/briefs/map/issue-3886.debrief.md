1. **What cost the most.** First, a wrong fix: I changed `KeptBytes` in `bytes.rs` (Rust) before I had read the lowered `Row`. Its field was `&'a [u8]`, so no `Bytes` owner existed, and I reverted the change. Second, getting rustc's full error: `target/nikaia/build/p/Cargo.toml` points its `path` at the `.nika` file, so I copied `gen/p/p.rs` into a scratch crate, a 629 MB build.
2. **What I looked up that the brief could have given.** ADR-373 D1/D4 and where `keeps_its_bytes` is used: `emit_core_args`, `emit_function`, `emit_core_reads`. Also the D27 `stores` format (`v:s`) in `views.nika`, and that `nikaia.contracts` does not write `stores` out.
3. **Checks.**
   - Run: the probe matrix (5 call forms plus the issue's), `known` before and after, `--filter` bytes, keep and par_fold, `it bytes_owner::`, clippy, pre-push.
   - Wasted: the `kept_bytes` std test and the scratch-crate build for the reverted Rust fix.
   - Partly wasted: the `param` probe's second failure, since it is an older defect.
4. **One change.** Tell the builder to read the lowered `gen/<pkg>/<pkg>.rs` signatures of both sides of a call (field types and parameter types) before blaming a helper or a pass.
5. **What the issue lacked.**
   - `wrong I7`: it suspected `emit_fold.nika`, but a plain `c.add(b)` with no grammar fails the same way.
   - `broke I5`: no form without the grammar was probed, which would have ruled the fold out at once.
   - `knowledge: Probes | to read rustc's raw error for an NK1343, build the generated gen/<pkg>/<pkg>.rs as a scratch crate that depends on crates/nikaia-std, since target/nikaia/build points its bin path at the .nika file.`
6. Traps for the next builder:
   - `Fact: Lowering and lower-std | a `ref Bytes` struct field or map key lowers to `&'a [u8]`, not `&'a Bytes`, so only a keep through a clone or a cut can take a `Bytes` with its owner (ADR-373 D4).`
   - `Fact: Probes | NK1343 "temporary value dropped while borrowed" at a `keep` argument points at the call-site wrapper `&*nikaia_std::bytes::kept(..)` (emit_core_args.nika), decided by `keeps_its_bytes`.`
7. `Fact: none`. My brief named no topic section, and I measured no figures.
