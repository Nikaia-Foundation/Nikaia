1. **Most time:** four build cycles of about 10 minutes each. One went on a guess I hadn't checked: that `own` was true for a dependency's function. The trace showed `own=false` and `mixed=1`, so my first condition should already have held, and I never found out why the first build still refused. The other loss was writing a probe that was itself wrong (it moved `base` while `line` still read it).
2. **Looked up:** ADR-text-representation-v2 D23; which items were already built (`git log -S IntoEither` showed the 0.0.216 / ADR-232 commit); the `own_contracts` / `world.library` lookups; the #3162 test to copy for a two-package setup; the `Or` impls in `index.rs`. A line in the brief saying "items 1–2 already built, see `emit_function.nika` around line 1464 and `declared.nika` around line 462" would have saved about 8 turns.
3. **Checks:** the cycle, probes, the three tests with `--both-settings`, fails-before on `$NIKAIA_OLD` and with a HEAD-std sysroot, clippy, and pre-push. Wasted: the first test run without a `.stdout` (it passes trivially), and the extra build for the trace, which a better-placed first trace would have made unnecessary.
4. **Change:** builder.md should say that `commit.nika` refuses a lowered file without `lowered.rs`, so two compiler fixes can't be split into separate commits once both are lowered; plan them as one commit.
5. **What the issue lacked:**
   - `wrong I5`: the probe used `usize` (NK1135), and with `int` it already built, because `greet` never keeps `who`.
   - `broke I7`: the issue didn't say which of its *To build* items were already built (tier pass, ledger column).
   - `knowledge: Probes | a test that writes no .stdout passes trivially; bless it and read the output.`
6. Fact lines:
   - Fact: Core | `commit.nika` refuses a staged `lowered/` file unless `lowered.rs` (`LOWERED_DIGEST`) is listed too, so two lowered fixes go in one commit.
   - Fact: Probes | A two-package probe needs two dirs with `nikaia.toml` (`xlib = { path = "../xlib" }`) and `nikaia run` in the user dir; `a_mixed_published_field_is_written_and_kept_from_another_package.nika` is the template.
   - Fact: Probes | Moving text into a kept library parameter while a view of it is still read is NK1343 across packages (NK2305 only within one); keep such moves after the view's last use.
7. Fact: Ledger and bounds proofs | A dependency's `mixed` parameters reach `check_arguments` as `contract.mixed` (`own=false`), and the emitter reads them via `own_contracts.functions["pkg::fn"]` (2026-12-14, commit 7fbe80637).
