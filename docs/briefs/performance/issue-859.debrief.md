1. **Most cost:** the copy rule. My first `T::access` build printed `owned` for a `Shared` value. Finding out why took about eight turns: `check_function_reflects_on` only copies a generic per type when it asks `T::kind` or `T::name`. In the first part of the run, finding where field docs enter the AST and pass through `node_numbers` also cost turns.
2. **Looked up:** ADR-330 D8 (what `Access` is) and D6 (only `meta::Type` is build-time only). Also how kind comparisons are emitted (`emit_core_flow` `kind_compares`, `emit_misc` `kind_named`), and that std has no `meta` module. After compaction I had to dig the issue text out of the transcript, because the brief file does not inline it.
3. **Checks:** two build cycles, `--bless` of the new test, neighbour tests in both settings, clippy, fmt and pre-push. Wasted: the first cycle, which a probe of a generic asking only `T::doc` before building would have saved. Also a `nikaia lower` whose stray `nikaia.contracts` and `nikaia.derived` files I had to delete.
4. **Change:** have the brief file inline the issue text, not only the prompt, so a run that loses its context can re-read it. And add to builder.md: "a new reflected member (`T::x`) also goes into `check_function_reflects_on`."
5. **Issue lacked:**
   - `broke I3`: no *Done when* section, so whether `T::access` as a value belongs to the issue was left to me.
   - `wrong I13`: the 0.0.1317 status says step 3 is done, but `T::doc` and `T::access` were not built.
   - `rules-gap`: ADR-330 D8 does not say whether `meta::Access` exists at run time or which module holds it, and the issue did not flag that as open.
   - `knowledge: Lowering | a generic function is copied per type only when check_function.nika check_function_reflects_on sees its member; otherwise it stays one generic and reads no copy's type.`
6. Traps for the next builder:
   - `Fact: Core | nikaia test --bless writes no .stderr for a refused program; write it with nikaia check tests/X.nika 2> tests/X.stderr from tests/compiler.`
   - `Fact: Core | nikaia lower tests/X.nika leaves nikaia.contracts and nikaia.derived in tests/compiler/tests/; delete them before committing.`
   - `Fact: Lowering | a T::member that must see the copy's type also needs its name in check_function_reflects_on, or the emitter reads the generic parameter.`
