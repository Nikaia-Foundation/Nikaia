1. **What cost the most:** a `lower-std` on the old binary, run on the new, untested `trust.nika`. It took 5m46s only to report one parse error (`contract.provenance!`; `!` is not a Nikaia operator). After that came about six probes of the `Vec[String?]` read, every one refused (NK1103, NK1125, NK1245, NK1343). Reading all of trust.rs and panics.rs before judging whether they could move also cost time.
2. **What I looked up that the brief could have handed me:** how the crate's Rust is called from Nikaia (`crate.contracts` entries, `compiler::` flat names, glob export at the crate root, so names need a prefix). Also where LedgerOps is used (about 20 test files import it by name), and the spec lines "there is no `T??`" (Part I 3.5, around line 3934) and the flattened map read (around line 1660).
3. **Checks:** the dependency check and the freshness check were useful. The probes of the `??` defect were useful. The `lower-std` before any parse check was wasted. No build or tests ran, since nothing was committed.
4. **One change that would save the most:** builder.md should tell a builder to parse a new `.nika` alone first (`nikaia check` on the one file, or a `fmt` scratch copy) before the first `lower-std`.
5. **What the issue lacked:**
   - `rules-gap`: the issue does not say whether the Rust trait that keeps `use nikaia::testing::contracts::LedgerOps` working in the unchanged tests counts as glue to delete or as the allowed B0 facade.
   - `broke I7`: items 2-4 (core.rs, host.rs, mod.rs) are listed as separate items, but core.rs's `Baton`/`Checker::nikaia` crossing exists only for the Rust `Checker` in mod.rs, so they move as one. No probe shows that a record with `CheckWorld` lifetimes can be written in Nikaia.
   - `rules-gap`: no probe of the `T?` element reads the moved code needs (`first()`, `[i]` on a `Vec[T?]`). Both fail today.
   - `knowledge: Lowering | trust.rs's analyse_in uses std::ptr::eq to pick its own unit, and Nikaia has no pointer identity, so the moved code takes the unit's index and the Rust caller computes it.`
6. **Traps the next builder will meet:**
   - Fact: Core | A new `.nika` in `crates/nikaia/src` is first parsed by the old binary's `lower-std`, which costs about 6 minutes even when it stops at a parse error, so check the file alone first.
   - Fact: Lowering | Reading an element of a `Vec[T?]` is broken today (`v.first()` is typed `T??`, `v[i]` gives NK1343 after rustc), so Rust `.first().and_then(|x| x.as_deref())` cannot be moved yet.
   - Fact: Core | Lowered items of `crates/nikaia` are glob-exported at the crate root, so a moved module's names need a prefix (`trust_analyse`) and the facade renames them back for the tests.
7. **For the next builder in this area:**
   - Fact: none for a figure; I measured none. In run 5 (2026-12-21) the old-binary `lower-std` of `crates/nikaia` took 5m46s even though it stopped at a parse error.
