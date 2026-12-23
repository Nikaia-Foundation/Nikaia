Result: done
Files: crates/nikaia-std/src/simd.rs tests/compiler/tests/simd_select_by_a_compare_is_one_blend.nika tests/compiler/tests/simd_select_by_a_compare_is_one_blend.stdout
Commit: simd: a compare's mask is copied whole again, so a select by it is one blend
Body: `mask_of` (97c5decdf, merged into this lane 2026-12-23) built the mask of a sixteen byte compare by testing each byte. LLVM then read `simd::select` by it as arithmetic on lanes: vpcmpgtb, vpand, vpmaxsb and vpor where one vpblendvb does. fannkuch-redux counted 29,583,831 instructions at n 9 (x86-64-v3) instead of 23,709,362, and took 1.11x C #6 on one thread instead of 1.03x. The mask is now copied whole by `lanes_of`, as every other sixteen byte operation is, and `mask_of` is gone. The three instructions a row it saved brc were against the old `from_le` copy: examples/1brc.nika over 100000 rows now counts 16,242,481 against 16,244,139 with it (x86-64), 16,043,553 against 16,047,787 (x86-64-v3). Existing Rust, less of it than before.
Part: #4534
Changelog: `simd`: a select by a compare of sixteen byte lanes is one blend instruction again; fannkuch-redux counts 20 % fewer instructions at x86-64-v3 than with the per-byte mask.
Reviewed: ef56612151a00472226514397b0d47187ba6a49b7e090c01d8bc36ec8ba91e2a
Pushed: local 6f73ebfc045a20f2b0956cfaa3a31f9b4332539a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
