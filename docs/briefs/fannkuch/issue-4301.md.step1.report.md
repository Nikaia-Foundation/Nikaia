Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/simd_splat_repeated.nika tests/compiler/tests/simd_splat_repeated.stdout tests/compiler/tests/simd_splat_repeated.stderr
Commit: check: a vector repeated in a list of vectors takes the element type, as a list written out does (ADR-377 D3)
Body: `[simd::splat(0); 16]` where `Array[simd::Fixed[u8, 16], 16]` is declared drew NK1245 while the same 16 splats written out passed: check_core_list_repeat never handed the declared element type to the repeated value; it now does, as check_core_list_literal does (check_simd_wanted/check_simd_element). Found building speed.nika for #4301; the test fails on the unfixed compiler (NK1245 for both splats).
Part: #4301
Changelog: Vectors - `[simd::splat(x); N]` in a list or `Array` declared of vectors takes the vector type, as a list written out does (ADR-377 D3).
Reviewed: 1b235f11fb77cfb911302e33d5d345d16cff60114ab51f47dc618137907cf24b
Pushed: local e9fd94f7b24ebe9cbeb3520862df7aca7ea27b34
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
