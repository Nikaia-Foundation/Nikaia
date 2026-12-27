1. **Cost:** three build cycles (10m52, 6m01, 3m34). The second was partly wasted: I assumed a private grammar's typed entry had a ledger contract, and it has none.
2. **Looked up:** how the checker finds another package's grammar (`check_core_dsl_grammar_in` over `world.beside`), how `hidden` and `offered` work in `grammar_types.nika`, and ADR-403 D1 on a package's own tests.
3. **Checks:** `lower-std` with its fixpoint, `--known`, four test filters, clippy, and pre-push (twice, once per commit). Wasted: the first clippy run, whose output I cut at 10 lines of warnings, so I ran it again for the exit code. I also ran a stray `cp` onto `/dev/null`, which is forbidden; I checked the device and it was intact.
4. **One change:** have `builder.md` say to dump what the checker sees for each probe shape (ledger entry present or not) before the first build. That would have saved cycle two.
5. **Issue lacked:**
   - `rules-gap`: the neighbouring shapes of the same help text (a private method, a typed entry, a `dsl` block) were not named.
   - `knowledge: Lowering and lower-std | A grammar entry that takes types has no contract in the ledger a consumer sees, so resolve_call returns null for lib::G::read.`
6. **Traps:**
   - `Fact: Probes | A two-package probe needs lib/ and app/ with a path dependency; probe the typed form G::read[i64] apart from the plain entry, since they take different paths in the checker.`
   - `Fact: Core | Read clippy by its exit code, since the manifest's unused-dependency warnings fill a cut output although the run is green.`
7. **Same area:**
   - `Fact: Package privacy (NK1110) | Key files: check_access.nika (reachable, check_access_made_public), check_core_call.nika (check_core_call_filled), grammar_types.nika (grammar_types_beside, hidden).`
   - `Fact: Package privacy (NK1110) | Measure with nikaia test --filter private in tests/compiler: 15 passed on 2026-12-25 at a6f790961f.`
   - `Fact: Package privacy (NK1110) | Names in privates_reached lose their NK1110 in the package's own tests, so a refusal that must stay there removes its span from that map.`
