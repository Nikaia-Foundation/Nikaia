1. **Cost:** the build cycle took most of the time (about 15 minutes, mostly the re-proving `lower-std` and the build), then pre-push's `expectations` step (1138 tests). Most turns went on finding where the checker records a read of a name, and on three slips in my own test (`comptime if`, `p"…"`, `len()` on text).
2. **Looked up:** `facts.declared` / `CheckDeclared::Binding(id)`, `check_main.nika`, the point in `check_function_fn` where the parameters' frame still stands, and the `signed` loop in `emit_function.nika` that silences rustc per parameter.
3. **Checks:** build, `lower-std` and its fixpoint, fmt, clippy, 31 `it` tests, the new tests (failing on the old binary), neighbouring tests, the warnings census, pre-push. Little was wasted: the `specification` example run repeated what the `specification::` test checks, and one `lower-std` ran on a test that did not parse yet.
4. **One change:** have builder.md say that a new warning is first run over the repository's own programs (`scripts/warnings.nika` on those that have the shape), before the build cycle's long checks.
5. **Issue lacked:**
   - `broke I11`: it did not name the vendored `benches/vcf/nikaia-vcf/src/main.nika`, whose unread `stats` turns the census red (built).
   - `knowledge: Core | The checker records which binding each name use resolves to in `facts.declared` (`CheckDeclared::Binding(id)`), so an "is it read" question needs no new walk.`
6. **Traps:**
   - Fact: Core | A new checker warning also counts in vendored programs such as `benches/vcf/nikaia-vcf`, so run `scripts/warnings.nika` on every program with that shape before committing.
   - Fact: Core | `visited_in_block` skips `match` guards, field shorthands (`P { name }`) and names inside a `dsl` block, so a search for reads of a name must handle those itself.
   - Fact: Probes | Nikaia has no `comptime if` and no `p"…"` literal, and `len()` on text is NK1383 (write `s.bytes.len()`).
7. Fact: none
