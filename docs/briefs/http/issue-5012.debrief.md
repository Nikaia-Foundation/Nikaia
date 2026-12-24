1. **Most cost:** the build cycles (up to about 20 min each with other lanes building) and finding the shapes one after another: other package, other file, brackets, slots, private types, transitive dependency. Late extra rounds went to a repeated NK1395 warning, a dead-code warning, NK1111 in my test text and one unformatted line.
2. **Looked up:** ADR-specialization-1 D9, which already decides that the caller's package holds the copy; how typed grammars are copied (#3583: `grammar_types.nika`, `grammar_packages.nika`, `complete_packages`); what `Host.beside` holds.
3. **Checks:** probes on old and new binaries, new tests at both settings, nine output-test filters, `it` modules (359 passed), clippy, fmt, `warnings.nika`. Wasted: `cargo test -p nikaia-compiler --lib` (0 tests), `units::parser::`/`modules::`/`check::` (no such modules), `pre-push.nika` with nothing staged (most checks skipped), a second full findings run to confirm the count. I also started a job ending in the forbidden `git reset` and stopped it before that line ran.
4. **One change:** have `builder.md` ask for `fmt` and `warnings.nika` on new tests and touched files before the last cycle, and say how to run pre-push on unstaged work.
5. **The issue lacked:**
   - `rules-gap`: the existing mechanism to extend (#3583's copies of typed grammars) was not named.
   - `rules-gap`: the neighbouring shapes (a walk in another file, `f[f.ty]`, a transitive package) were not listed as in or out of scope.
   - `knowledge: Lowering | A function over S::fields, S::functions or T::kind is written only as copies, and ADR-specialization-1 D9 puts another package's copy in the calling package.`
6. **Traps:**
   - `Fact: Core | Host.beside holds the files of the whole program, dependencies included, so a per-package harvest must filter on package.`
   - `Fact: Core | EmitWorld.items holds only the current file, so ask self.own_contracts about a function in another file.`
   - `Fact: Core | A test that embeds program text draws NK1111 when a {name} in it matches a name in the test's own scope, such as the helper said.`
   - `Fact: Core | Another package's function without sync counts as able to pause, so assert and grammar actions refuse it (NK1194, NK2209).`
7. **Next builder, same area:**
   - `Fact: Copies across packages | Start at grammar_types.nika, grammar_packages.nika, check_program.nika (check_program_copies_called) and parser/mod.rs (complete_packages); methods, comptime parameters and transitive packages are still open (ed9f95fbdd, 2026-12-24).`
   - `Fact: Copies across packages | lower-std --sysroot crates --findings took 4m20s and reported 490 warnings in 294 files, none above the census (2026-12-24, ed9f95fbdd).`
