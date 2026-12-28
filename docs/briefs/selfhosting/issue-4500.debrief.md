1. **What cost the most:** build cycles. Three of the five rebuilds were wasted:
   - Cycles 2–4 did not rebuild the tier pass: once `contracts_core` used the new signature, the old binary refused it, and `lower-std` writes nothing when one file is refused. The fix was to revert the signature for one cycle, build, then reapply it.
   - The cross-file `Sync` enum was a third cause I only found after the single-file probes passed.
2. **What I had to look up:** the tier pass only knows enums declared in the file it walks (`declared.variants` and `variant_fields`). Other files reach it only through `ask.beside`, and that held struct fields only. I also had to learn how `lent_root` and `lent_parameter` work, and that an arm's `=> return x` goes through `tier_return` without `tail_back`.
3. **Checks run:**
   - Useful: probes p1–p15, the new test, filtered `nikaia test` runs, `it contracts::`, clippy, pre-push including `expectations`.
   - Wasted: `warnings.nika` with no paths (it counted 0 files); `--update` on one file, which rewrote the census for the whole package, so I put it back by hand; one HEAD-binary findings run, which only confirmed the drift was there before me.
4. **One change that would save the most:** builder.md should say: "A change whose `.nika` caller needs the new compiler (here `contracts_core`) is applied only after the compiler fix has been lowered and built; `lower-std` writes no file while any file is refused."
5. **What the issue lacked:**
   - `wrong I7`: it named one cause; there were three (an arm's `return` lost the tail, payload bindings were never marked lent, enums of another file were unknown to the tier pass).
   - `wrong I9`: the driver's note said *To build* was missing, but the issue has it.
   - `knowledge: Lowering | lower-std aborts without writing any lowered file when one std/compiler file is refused, even a file unrelated to the change.`
6. **Traps the next builder will meet:**
   - `Fact: Lowering | lower-std writes nothing while any file is refused, so a .nika change that needs the new compiler waits until the compiler fix has been lowered and built.`
   - `Fact: Core | scripts/warnings.nika -- --update on one compiler file rewrites the census for every file of the package, and NK1261 already drifts low on HEAD (assets.nika 0 against census 4, fba491cb5, 2026-12-21), so keep only your own file's line.`
   - `Fact: Core | target/fast/nikaia run scripts/warnings.nika with no PATH counts 0 files and says green; pass the changed paths.`
7. **For the next builder in this area (text tiers):**
   - `Fact: Text tiers | Enums of other files reach text_tiers.nika only through tier_beside_fields (ask.beside), keyed Enum::Variant since fb41ebd5 (2026-12-21); declared.variants and declared.variant_fields hold only the enums of the file being walked.`
   - `Fact: Text tiers | Open defect: let n = h.name; return n under ref Holder -> String still draws NK1104 at fb41ebd5 (2026-12-21), while return h.name is accepted.`
