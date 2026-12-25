1. **Cost:** measuring the unmerged engine took the most turns. Two "new" runs silently counted the old macro (peek 42,108,845 and 42,108,895), and a third attempt with direct `cargo` failed to build. I also reran both winnow-grammar suites because my first summaries were cut by `head`, and waited on PR CI.
2. **Looked up:** how to build a Nikaia program against a local winnow-grammar, where the program's pin comes from (the compiler binary writes it), how to open a PR here (REST only, `gh pr create` gets 403), and that `packages/parser-generator` mirrors `first_bytes.rs`.
3. **Checks:** the model and parser tests (the parser test also without the fix), workspace suite, edge mode, clippy, fmt, doc, `compare-perf.sh`, callgrind. Wasted: the first run of both suites and the two false measurements. `compare-perf.sh` built identical binaries in every case, so it showed no loss but did not exercise the gain, and PR CI runs that comparison anyway.
4. **One change:** give briefs that touch winnow-grammar the `cargo` wrapper recipe from (6).
5. **Issue lacked:**
   - `broke I9`: *To build* omits `packages/parser-generator/src/first_bytes.nika` and the lookahead paragraph in `benches/vcf/README.md`.
   - `rules-gap`: item 2 waits for the owner's merge, so one run cannot finish the issue; no rule I know of asks for a split there.
   - `knowledge: Measuring | A generated program's winnow-grammar pin comes from the compiler binary, not from NIKAIA_SYSROOT.`
6. **Traps:**
   - Fact: Measuring | To count an unmerged winnow-grammar, put a `cargo` wrapper first on PATH that adds `--config 'patch."https://github.com/keywan-ghadami/winnow-grammar".winnow-grammar.path="DIR"'`; a changed sysroot pin or a project `.cargo/config.toml` silently counts the old macro.
   - Fact: Measuring | After such a build, check that `winnow-grammar-model` has no `source` line in `target/nikaia/build/Cargo.lock` before trusting the count.
   - Fact: Core | Open a pull request with `gh api repos/OWNER/REPO/pulls -f title= -f head= -f base= -F body=@FILE`; `gh pr create` gets a GraphQL 403.
7. **Next builder:**
   - Fact: Grammar | First-byte guards: winnow-grammar `winnow-grammar-model/src/first_bytes.rs`, used in `winnow-grammar-macros/src/codegen/variants.rs`, mirrored in `packages/parser-generator/src/first_bytes.nika`.
   - Fact: Grammar | VCF bench grammar, 56,649 records from `vcf.nika -- --input 56649`, opt-level 3, callgrind: `peek("#C")` 42,108,895 Ir at pin `f148143`, 41,429,054 with winnow-grammar #95 (`33b3958f`); `"#C"` 41,428,921 and 41,428,930 (2026-12-22, run issue-4572).
