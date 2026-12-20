1. **Most cost:** the separate format-only commit. `nikaia fmt` rewrote three hunks of `check_simd.nika` that were not mine, so I had to format a copy of HEAD's file, swap it into the tree, commit it and restore my version. After that came `--bless`, which does not create a missing `.stderr`, so I had to write it from `check` output by hand.
2. **Looked up:** ADR-377 D12, D16 and D9, the checker's `a_shuffle_out_of_lanes` and `check_simd_integer_only`, and where `simd` is specified (Part I, not Part II). The issue already named the files, so this was cheap.
3. **Checks run:**
   - one cycle (`lower-std`, build, `lower-std`), then a rebuild that was a no-op
   - the issue's probe
   - `nikaia test --both-settings` on the new tests and on all `simd_` tests
   - the fails-before run on `$NIKAIA_OLD`
   - `clippy`, `cargo fmt`, and `pre-push` twice
   - `cargo test -p nikaia-std --lib simd::`, which was wasted: the module has 0 unit tests.
   - The first `--bless` run was also wasted.
4. **One change:** builder.md should say that `nikaia test --bless` does not create a missing `.stderr` or `.stdout`. A new refusal test gets its `.stderr` from `nikaia check tests/X.nika > tests/X.stderr 2>&1`, run inside `tests/compiler`.
5. **What the issue lacked:**
   - `wrong I2`: To build item 4 points to Part II's `simd` section, but `simd` is specified only in Part I, `10-nikaia-light.md`, at about line 1188.
   - Otherwise complete. The probe, files, ADR and expected output were all exact, and the comment's float case was right.
6. **Traps:**
   - `Fact: Core | nikaia test --bless rewrites an existing .stdout/.stderr but never creates one; write a new refusal test's .stderr with nikaia check from tests/compiler.`
   - `Fact: Core | with is a reserved word in Nikaia, so a local named with is refused by fmt and the parser; pick another name.`
   - `Fact: Core | Some crates/nikaia-compiler/src/*.nika are still not fmt-clean at HEAD (check_simd.nika was not, 2026-12-15, 0d2966e61); run nikaia fmt --check on a HEAD copy first, to plan the format-only commit.`
7. **Work area (simd):**
   - `Fact: simd | A new Fixed method needs three places: its std.contracts [fn."simd::Fixed::NAME"] entry, its Rust in crates/nikaia-std/src/simd.rs, and its lane-kind or constant checks in crates/nikaia-compiler/src/check_simd.nika, called from check_core_method.nika near line 1525.`
   - `Fact: simd | The simd tests run with nikaia test --both-settings --filter simd_ in tests/compiler: 19 programs, all green at 2845a29e (2026-12-15).`
