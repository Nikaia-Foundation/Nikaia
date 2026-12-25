1. **Most time:** six compiler defects on the way to the package, and about eight `lower-std`/build rounds of 3 to 7 minutes; two were lost to my own slips in one `.nika` file (`String?` compared with text, `match want ?? return {`). Next: five attempts at a WebAssembly wrapper the boundary would export.
2. **Looked up:** which entry-point shapes a `c-library` exports (ADR-284 D5-D7, D20), byte and slice forms, how an official package is registered (`project_members_official`), `print(Bytes)` for raw output.
3. **Checks:** package tests, 7 new compiler tests (also on the old binary), 1092 `tests/compiler` programs by filter, pre-push twice, part of `it`, clippy, ledgers, 15 files against `gzip -dc`. Wasted: `nikaia check` of a single compiler file (over 120 s, stopped), and most of the 1092 programs, since my filters were too broad.
4. **One change:** have `builder.md` say to write the whole package first and build it on the old binary with defects written around in a scratch copy only; that showed four defects at once.
5. **Issue lacked:**
   - `knowledge: Packages | An official package is registered in project_members_official (project_members.nika) and in Part III 17.3, and a new nika block there moves EXPECTED.txt and COMPILES.txt.`
   - `knowledge: Core | A c-library entry point exports only failures that are the entry file's own enums or std's errors, and no Bytes? result.`
6. **Traps:**
   - Fact: Core | `nikaia check` of one `crates/nikaia-compiler/src/*.nika` checks the whole package and can pass 120 s, so run it in the background.
   - Fact: Core | A WebAssembly entry point that changes its handle must not return text or bytes over 256 bytes, because the `.js` calls it twice; advance in one method and read in a `ref self` one.
   - Fact: Packages | After the last source change, rebuild a new package with an empty `NIKAIA_CACHE_DIR` before committing `nikaia.proofs`, or `--locked` calls it stale.
7. **Same area (gzip):**
   - Fact: gzip | Key files are `packages/gzip/src/main.nika` (`run` is the fast loop, `build` the tables, `crc` the checksum) and `tests/compiler/tests/use_gzip_natively_and_in_wasm.nika`.
   - Fact: gzip | Measure a stdin-to-stdout program with `NIKAIA_RUNTIME_CONFIG=FILE valgrind --tool=callgrind BIN < X.gz`, FILE holding `io-method = "blocking"`, against a static `-O3` zlib program.
   - Fact: gzip | Instructions against zlib 1.3 (2026-12-24, 28316b30): VCF 337.7 M / 345.6 M, VCF as bgzip 355.2 M / 342.5 M, text 283.2 M / 269.6 M; on bgzip, `memcpy` is 61.0 M of ours.
