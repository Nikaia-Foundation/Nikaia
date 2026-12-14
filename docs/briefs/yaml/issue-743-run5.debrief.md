1. **Most time:** waiting on the cycles (a cold lower-std plus build, about 15 minutes), the 110-test run, and two rounds of D7 debugging. `alpha1` turned out ASCII-only, and an entry has to consume the whole input, so my first test printed nothing and passed anyway.
2. **Looked up:** how a grammar's input kind reaches the checker (`bytes_grammars` in `check_core_pilot`, filled only at call sites), the item order in `check_program_program`, the `ParseInput` origin in `grammar.rs::covered`, and that NK1187 already means "a grammar element this engine lacks". The brief could have named these four places for D7.
3. **Checks:** touched programs at `--both-settings`, the `tests/language`/`build-time`/`logic`/`yaml` projects, `it` modules, the specification example, clippy, pre-push: all useful. The specification run caught block 24. Wasted: the first `--bless` attempt; a test with no `.stdout` "passes" and printed nothing.
4. **Change:** builder.md should say that a new output test passes while it has no `.stdout`. Run the program once with `nikaia run` on a scratch copy and read its output before blessing.
5. **What the issue lacked:**
   - `broke I8`: no order of slices in the body. Only a comment gives the D7 → D4 → D2 order, and the work is several runs.
   - `rules-gap`: D7 says nothing about a grammar entered with both text and a `Bytes` while writing `here`. I refused it with NK1187; that needs a decision.
   - `knowledge: Probes | a grammar is checked in item order, before the bodies that call it, so a fact the call sites gather (bytes_grammars) is not known while its rules are typed`
6. Traps for the next builder:
   - `Fact: Probes | a grammar entry must consume the whole input and alpha1 is ASCII-only, so a probe parsing "äb:cd" with alpha1 fails silently in a catch; print in the catch.`
   - `Fact: Core | a tests/compiler program with no .stdout passes whatever it prints, so read its nikaia run output before --bless.`
