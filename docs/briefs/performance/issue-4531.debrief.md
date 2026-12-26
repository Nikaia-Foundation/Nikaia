1. **Most turns:** getting the short-line cost back down. The first fix added 36 instructions a line, and five more variants (about 23 s of rebuild each, plus callgrind) brought it to 7. After that came the probe manifests (two wrong `[build]` keys) and the test program (two type refusals).
2. **Looked up:** the opt-level form for a probe (`[build.x86_64-linux]`, in `benches/vcf/README.md`), how std's own `test` blocks are run, and how a test feeds a child's stdin.
3. **Checks:** `lower-std` and build cycle twice, clippy twice, `tests/compiler` filters, `nikaia test --std`, pre-push, callgrind before and after. Wasted: two `cargo test -p nikaia-std --lib` runs that matched 0 tests, and the first clippy, whose output `head` cut before the verdict.
4. **One change:** `builder.md` should say that a fix in a std hot path is counted on the common case (short lines) as well as on the issue's probe, before the first full cycle.
5. **Issue:**
   - `wrong I7`: both suspects were false; the second comment had the right cause.
   - `rules-gap`: no limit was given for the common case's cost, so I judged +1.3 % acceptable myself.
   - `rules-gap`: the requested test checks output only, so it cannot catch the quadratic cost coming back.
   - `knowledge: Measuring | nikaia-vcf's figures need [build.x86_64-linux] opt-level = 3 in a scratch copy's manifest, since the vendored one builds at opt-level 0.`
6. **Traps:**
   - `Fact: Core | The test blocks of crates/nikaia-std/src/runtime/*.nika run with nikaia test --std --filter TEXT; cargo test -p nikaia-std --lib -- runtime matches 0 tests and still says ok.`
   - `Fact: Measuring | An opt-level in a probe's manifest goes under [build.x86_64-linux]; a plain [build] refuses the key opt-level.`
7. **Work area, standard input readers:**
   - `Fact: Standard input | Held in crates/nikaia-std/src/io.rs is the one buffer behind byte_lines, read_line and read_exact; take_byte_line is its hot path, and a second caller of byte_line_cut or an #[inline] on take_byte_line changed what LLVM inlines there.`
   - `Fact: Standard input | nikaia-vcf at opt-level 3 over 20,000 short records counts 10,599,664 instructions, and a 300 MiB line takes 0.34 s and 258 MB (2026-12-23, f46be299).`
   - `Fact: Standard input | Measure with NIKAIA_RUNTIME_CONFIG naming a file with io-method = "blocking", then valgrind --tool=callgrind nikaia-vcf < FILE (2026-12-23, f46be299).`
