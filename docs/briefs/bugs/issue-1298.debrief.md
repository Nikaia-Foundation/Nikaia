1. **Most cost:** two build cycles instead of one. My first edit used `typed ?? return` and then read `typed` again, which `lower-std` refused (NK2105). A standalone `nikaia check` on a compiler `.nika` ran past 5 minutes, and I killed it.
2. **Looked up:** where the emitter picks `proven::read` vs `proven::slot` (`emit_core_places.nika`, gated by `flow.in_a_place`). That traced back to `changed_elements`, set in `check_core_method_changes`. I also looked up ADR-278 D18 (the `mutates` column) and `resolve_method`. Diffing `nikaia lower` output between the trait-method name and a renamed one found the gate fast.
3. **Checks:**
   - Useful: the package run of the probe on HEAD, the two-file `lower` diff, the fixpoint check with md5 sums, the new test with `--both-settings`, a filtered run of 10 related tests, and `pre-push`.
   - Wasted: the standalone `nikaia check` of `check_core_method.nika`.
4. **Change that would save the most:** builder.md should say that `nikaia check` on one `crates/nikaia-std/src/compiler/*.nika` is no faster than `lower-std`, so go straight to the cycle.
5. **What the issue lacked:**
   - `wrong I7`: the issue's suspected cause, the emitter choosing `index::get_mut` by method name, was not it. The cause is in the checker: `check_core_method_changes` requires every method of that name, on any type, to agree; it sets `changed_elements`, which the emitter reads. The emitted call was `proven::read`/`proven::slot`, not `index::get`.
   - `knowledge: Lowering | `nikaia lower F.nika` writes `F.rs` beside the file, and diffing two variants of a probe finds the emitter's gate faster than reading code.`
6. Traps for the next builder:
   - `Fact: Core | In compiler `.nika`, `let r = opt ?? return` moves `opt`, so testing `opt != null` afterwards is NK2105; test it before the `??`, or bind a bool first.`
   - `Fact: Core | `nikaia check` on one `crates/nikaia-std/src/compiler/*.nika` runs for minutes; use the first `lower-std` of the cycle to find refusals.`
