1. **Most turns:** the NK1343 rustc refusal in `logic`'s test variant (`BTreeMap<Text,_>` vs `BTreeMap<EitherText,_>`). rustc blamed `sv_walk.nika:544`, not my file, so I spent a full lower-std/build cycle plus three probes finding it. None of the probes (single file, small package) reproduced it: both refuse correctly with NK1102. After that came the shapes `assert` refuses (NK1194 `??` inside an assert, NK1207 `assert(false)`), each found only by a test run.
2. **Looked up:** how the claims must be stated (ADR-269 D5/D17: top asserts are preconditions, the last is the claim; ADR-380 D2 `unproved-claims`). I also had to look up that `packages/logic` is lowered into the compiler, so editing it needs the lower-std cycle while `logic-sound` does not. And `check --asserts` takes a file, not `--project`.
3. **Checks run:** two lower-std/build cycles, clippy, fmt, logic filtered tests, logic-sound tests (18 passed), pre-push, `check --asserts` census. **Wasted:** the small-package NK1343 repro, which did not reproduce. I also ran pre-push's `expectations` twice to show it was already red on develop.
4. **Change that would save most:** for the `logic` package, the brief should say that editing it re-lowers into the compiler (full cycle, a clippy lint in `lowered/logic/` from an unused `mut`), and that `logic-sound` is the cheap place for tests.
5. **What the issue lacked:**
   - The issue's signature `lg_lin_value(lin, a: ref Vec[BigInt])` does not fit `LgLin`, whose terms are keyed by String name. I built it over a map instead. I don't recall which `docs/issues.md` rule covers a signature, so I can't name the I-number for this `wrong`.
   - knowledge: Core | `packages/logic` is lowered into the compiler, so every change there needs lower-std, a build, a second lower-std and clippy over `lowered/logic/`.
   - The issue doesn't say whether #798 and #386 are dependencies or only census classes. I read them as classes because there is no Needs line, and still put #798 under `Needs:`. rules-gap.
6. **Traps:**
   - Fact: Lowering | In a lowered package's test variant, `map.insert(name, k)` with a String from a `Vec[(String, i64)]` of literals can pass the checker and fail in rustc (NK1343 EitherText vs Text, blamed on another file); `name.clone()` fixes it.
   - Fact: Core | `assert(...)` refuses a condition that jumps (`x ?? return`, NK1194) and `assert(false)` (NK1207); bind the value with `let` first, or return an optional.
   - Fact: Core | `nikaia check --asserts` takes a `.nika` file path, not `--project`.
7. **Work area:**
   - Fact: Ledger and bounds proofs | The R/S checker's claims are in `packages/logic-sound/src/lg_sound.nika` and their meaning in `packages/logic/src/logic_meaning.nika`. Census command: `nikaia check --asserts packages/logic-sound/src/lg_sound.nika`, 21 asserts, 0 proved (2026-12-20, binary 3018af6c, commit 0179ca7f).

My final report has 21 lines, over the brief's limit of 15.
