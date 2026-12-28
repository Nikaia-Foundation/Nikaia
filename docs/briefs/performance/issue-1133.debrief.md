1. **Most cost:** before compaction, threading `mut_names` through the AST, parser triples, checker and emitter. Those are about 12 `.nika` files and the Rust grammar, each found by grep. After that, finding which program to measure: #2382's report never named the file it checked, so I timed candidates and picked one myself. One timing run of `libraries.nika` hung for 10 minutes for nothing.
2. **Looked up:**
   - The ADR is `adr-views-v4.md`; the brief's `adr-views-2.md` does not exist.
   - Where `mut_view_reads` is read in the emitter.
   - That `packages/logic` is lowered into the compiler, so `nikaia check` runs the changed code.
   - The NK1307 text sits in `parse_findings.nika`.
   - Which tests carry the old NK1307 and NK1306 text.
3. **Checks run:** the lower-std / build / lower-std cycle twice plus a fixpoint build; the 8 new or touched programs with `--both-settings`, and on the old binary (7 failed there, as expected); a filter run of 111 programs; the logic package tests; the `it` parser tests; clippy; fmt; pre-push; callgrind before and after.
   - **Wasted:** the `libraries.nika` timing run. Also two script tests run with a binary named `new-nikaia` (they need the basename `nikaia`), plus their rerun. And `--lib parser::`, which matched 0 tests.
4. **One change:** the brief should name the program and the command #2382 measured, so the Ir figures can be compared with its 678M / 100M.
5. **What the issue lacked:**
   - `wrong I5`: it says the form "removes one of those clones". The names must still be copied into `rank_names`, so only the BTreeSet goes. The clone count stays at two, and `lg_contradictory_at` dropped only 45.96M → 43.92M.
   - `broke I5`: the 100M figure comes with no command or program to reproduce it.
   - `wrong I3`: the ADR link `adr-views-2.md` does not exist; it is `adr-views-v4.md` §6 / D24 / D27.
   - `knowledge: Lowering | packages/logic is lowered into the compiler, so a change to it needs lower-std, and the package test rewrites nikaia.derived, .lock and .proofs.`
6. **Traps:**
   - Fact: Core | `nikaia test --bless` writes no `.stderr` for a refused program that has none; create a placeholder `.stderr` first, then bless.
   - Fact: Core | Script tests need the binary's basename to be `nikaia`; a copy named otherwise fails with "no such file: target/fast/nikaia".
   - Fact: Core | When `commit.nika` reports "could not update the shared index", `git status` shows the committed files as `MM`; `git restore --staged` them by name (deleted paths fail the pathspec).
