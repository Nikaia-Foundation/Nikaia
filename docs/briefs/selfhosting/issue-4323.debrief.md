1. **Most turns and time:** tracing the cause through `text_tiers.nika`, about 1.5k lines of flow logic (`flow_value`, `going_into`, `extends_linked`, `mapped`, `hand_value_over`). I found the `return`-lambda gap only after the `{ make(k) }` variant behaved differently. The first `lower-std` with the old binary also took about 4 minutes.
2. **Looked up:** that the pass writes `.into_either()` and `.either_items()` into the program, where `lib.rs` imports `IntoEither` (line 223), and the emitter's `collection_clones` rewrite of `extend(xs.clone())`. A pointer to `text_tiers.nika` as the place where a mixed text type is decided would have saved most of this.
3. **Checks run:** the probe variants on `$NIKAIA_OLD`, a scratch package for the import claim, one cycle that held the fixpoint, `--known`, five `--filter` runs on both settings, clippy, fmt and pre-push. **Wasted:** the scratch package (two refusals before it ran, NK1337 and NK1102) only disproved the import claim.
4. **One change:** builder-facts *Lowering* should map each NK1343 bound to its pass. `Extend<Text>` / `List<&'static str>` means a text-tier join, so start in `text_tiers.nika`, not in the emitter.
5. **What the issue lacked:**
   - `wrong I7`: it suspected a missing `IntoEither` import in a package's lowered.rs. A two-file package lowers and runs with `into_either()` on HEAD, so the cause was the tier pass instead.
   - `broke I5`: the expected output was not stated as a property ("prints 4 then 2").
   - `rules-gap`: no list of variants already tried (`for` with `push` works; `clone()` / `iter().cloned()` fail too).
   - `knowledge: Lowering | A lambda ending in `return` handed `map` no kinds before #4323; the tier pass keeps that in `walk.lambda_back`.`
6. Traps the next builder will meet:
   - `Fact: Lowering | NK1343 with `&'static str` against `Text` comes from a text-tier join in `text_tiers.nika` (a mixed position must lower to `EitherText` and be wrapped by `hand_value_over`), not from the emitter or a missing import.`
   - `Fact: Probes and Scripts | A scratch package's `pub fn` result is a published D22 position (NK1102), so put the probe in a private fn behind a `pub` wrapper.`
   - `Fact: Lowering | `extend` from a `ref Vec[String]` parameter into a mixed list still draws NK1343 (`extends_linked` does not follow `ref` lists; my report's Found).`
7. `Fact: none`: no topic section was named, and I measured no figure.
