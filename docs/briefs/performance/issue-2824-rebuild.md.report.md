Result: done
Files: crates/nikaia-std/src/bigint.nika crates/nikaia-std/src/bigint.rs crates/nikaia-std/std.contracts
Commit: std::bigint keeps a value of one digit without a heap buffer
Body: Rebuilt on today's develop from branch ccr-06fe0ddf-s3vbn5 (its representation and ledger commits, merged by hand with develop's ADR-text-representation-v2 D42 wording and BigInt::compare lending other; bigint.rs re-lowered). BigInt gains a field low: a magnitude of one digit sits there with digits empty (vec![] allocates nothing), one of two digits or more is all in digits with low 0, zero is sign 0 low 0; each value has one form, so derived == and hash stay those of value. of/from_wide, add/sub (one summed helper; sub no longer clones a negated operand), mul, div_rem, gcd's word loop, compare, narrow, bits and to_text take a one-digit path, and a one-digit operand beside a long one goes through new digit loops (magnitude_add_digit, _sub_digit, _mul_digit and their in-place twins for add_own/sub_own), so no one-element list is made; the public API is unchanged; std.contracts gains the new helpers and the low field. Measured opt-level 3, codegen-units 1, io-method blocking, same output byte for byte, std of d7495f42 against this tree, one compiler: perf_bigint_spigot Ir 23,989,180 -> 15,557,081 (-35.1 %), allocs (memcheck) 18,083 -> 12,740 (-29.5 %); logic an_lra_pivot_past_i64_resumes_in_bigint Ir 15,986,184 -> 12,979,893 (-18.8 %), allocs 35,208 -> 25,898 (-26.4 %).
Fixes: #2824
Changelog: BigInt values of one digit live without a heap buffer: BigInt::of, and add, sub, mul, div_rem, gcd and compare on small numbers allocate nothing; the pidigits spigot runs 35.1 % fewer instructions and 29.5 % fewer allocations, the LRA pivot past i64 test 18.8 % and 26.4 %
Reviewed: 8322ff426842028df92c7bf475f3fc6b15c0ea9fd3578afd91a8d6bd5fa5bb4f
Pushed: local b2e6b35a2d2efc06ebc3d79c8b993b758b333d22
Tests: bigint_small_values (step 1 commit d7495f42, passes on $NIKAIA_OLD with HEAD's representation and after); tests/compiler bigint* + tethers_narrate_consuming_twins 9 passed; it contracts:: 58 passed (std ledger agrees with bigint.nika); packages/logic 55 passed; lower-std fixpoint clean, compiler build clean; pre-push green; no Rust changed beyond the lowered bigint.rs
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Friction: none
Disk freed: scratch measurement projects removed; project-tests cache 1.8G, disk 5.5G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
