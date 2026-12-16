1. **Most cost:** two extra `lower-std` rounds. The first was a name clash: the helper I called `counted` already exists in `check_words.nika`, and the compiler refuses a name declared twice in one package (NK1148). The second was NK1185 on a `??` between two map reads. After that came one more rebuild, only to change the help wording from "argument" to "parameter".
2. **Looked up:** how the checker knows a trait's parameters (the ledgers' `trait_params`, `traits`, `CheckWorld.here/beside`). I also checked that `bound_args` comes from both parsers with one list per bound. The issue named the right file (`traits.nika`, `generic_trait_refusals`) but not those functions.
3. **Checks run:** the probe on the old binary, the fails-before run with `$NIKAIA_OLD`, the trait/impl/bound test filter (197), `pre-push` with expectations, and clippy on `nikaia-compiler`. My first probe was wasted: a `/tmp` path is refused (it must be below the working directory), and the shell had no `nikaia` on its PATH.
4. **Change to the brief:** tell builders that compiler `.nika` files share one package namespace, so grep `fn NAME` across `crates/nikaia-compiler/src/*.nika` before adding a helper.
5. **What the issue lacked:**
   - `knowledge: Checker and views | a trait's declared parameters are read from the file's Item::Trait generics, then beside, then Ledger.trait_params, and a ledger trait without parameters only shows up in Ledger.traits.`
   - `rules-gap: the issue named NK1397 in its title but NK1399 in its body; the title was not updated after the code changed (4003db53).`
6. **Traps the next builder will meet too:**
   - `Fact: Core | every crates/nikaia-compiler/src/*.nika shares one namespace, so a new private helper whose name exists in another file is NK1148 at lower-std; grep fn NAME first.`
   - `Fact: Core | scripts/probe.nika --file wants a path below the working directory (e.g. target/<dir>/x.nika); a /tmp path is refused.`
   - `Fact: Checker and views | a ?? between two ledgers' map reads (world.own.X[k] ?? world.library.X[k]) is refused with NK1185/NK1102; loop over [world.own, world.library] instead.`
   - `Fact: Checker and views | nikaia fmt on traits.nika rewrites unrelated blocks (drift on HEAD), so format only your own hunks by hand.`
7. **For the next builder in this area:**
   - `Fact: Checker and views | generic-trait refusals (NK1398, NK1164, NK1399) live in traits.nika generic_trait_refusals, run from check_crossings; the tests are tests/compiler/tests/a_generic_trait_* and a_type_implements_a_generic_trait_once.`
   - `Fact: Checker and views | lower-std after a change to traits.nika also rewrites nikaia.proofs (2 lines), which goes into the commit (2026-12-16, af9eca4b).`
