1. **Most turns:** making Carcara accept the proofs. Two batches came back invalid: 44 because `and_neg`/`or_neg` need the literal `(not t)`, and 5 because nested constant products like `(* (* 4 256) …)` needed `poly_simp`. Each needed a dump, an export, a Carcara run and a fix. After that, I lost turns finding why 25,475 scripts don't read back: they `select` from a list declared `Int`, and some hold `div`.
2. **Looked up:** Carcara's rule semantics (`la_generic` strengthening, the `weakening` prefix rule, the RUP fallback of `resolution`) and how `lg_indexed`/`items_of_or` number atoms and ors. I also looked up the book-key vs dump-name hashing: the key is Base85N, which only the compiler has, and the name is hex. Finally, that a single-file program can't depend on a package.
3. **Checks:** a coverage pass over a full HEAD dump (35,250 certificates), the tool end to end (9,317 valid), tamper tests, the package test, `tests/compiler --both-settings`, three `lower-std` cycles, clippy and pre-push. **Wasted:** the first commit attempt, which failed `lowered-digest` because `lowered.rs` wasn't staged. One build cycle was spoiled by an edit I made during it.
4. **One change:** the brief should give the Alethe rule constraints Carcara enforces, plus a dumped script from each `NIKAIA_DUMP_QUERIES` family (list reads, `div`) to try first.
5. **What the issue lacked:**
   - `wrong I4`: it says to install `carcara-cli`, but no such crate exists; the right command is `cargo install carcara --version 1.2.0 --locked`.
   - `wrong I4`: it says `tools/alethe.nika`, but it must be a package, since a single-file program can't use `logic`.
   - `broke I4`: it doesn't say that list reads are dumped as `select` on an `Int`, so 5,511 of 14,828 entries can't be exported.
   - `rules-gap`: it doesn't say that dump file names can't be mapped to book keys without a compiler change.
   - `knowledge: Prover | the dump reaches only about 30 % of a book's R/S entries`: questions answered from a book trace or thread memory are not dumped (suspected, not checked).
6. Traps:
   - `Fact: Prover | Carcara's and_neg/or_neg need each negated literal written literally as (not t); an Alethe writer must not simplify (not (not x)) to x there.`
   - `Fact: Prover | Carcara 1.2.0 treats nested constant products such as (* (* 4 256) e) as opaque in la_generic; restate them with a poly_simp step first.`
   - `Fact: Lowering | a commit touching a lowered package file must stage crates/nikaia-compiler/src/lowered.rs too, or pre-push lowered-digest is red.`
7. Area facts:
   - `Fact: Prover | key files: packages/logic/src/logic_alethe.nika (lg_alethe_of) and tools/alethe/ (run: nikaia run --project tools/alethe -- DUMPDIR BOOK); install with cargo install carcara --version 1.2.0 --locked.`
   - `Fact: Prover | 2026-12-20, da9420b3a: a dump of packages/logic gave exported 9317, valid 9317, invalid 0, not exported 5511 (list reads), in 49 s.`
