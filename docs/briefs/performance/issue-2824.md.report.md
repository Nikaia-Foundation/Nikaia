Result: done
Files: crates/nikaia-std/src/bigint.nika crates/nikaia-std/src/bigint.rs
Commit: std::bigint keeps a value of one digit without a heap buffer
Body: BigInt gains a field low: a magnitude of one digit sits there with digits empty (vec![] allocates nothing), one of two digits or more is all in digits with low 0, zero is sign 0 low 0; each value has one form, so derived == and hash stay those of value. of/from_wide, add/sub (one summed helper; sub no longer clones a negated operand), mul, div_rem, gcd's word loop, compare, narrow, bits and to_text take a one-digit path, and a one-digit operand beside a long one goes through new digit loops (magnitude_add_digit, _sub_digit, _mul_digit and their in-place twins for add_own/sub_own), so no one-element list is made; the public API is unchanged. Measured opt-level 3, codegen-units 1, io-method blocking, same output byte for byte: perf_bigint_spigot Ir 27,515,737 -> 21,018,870 (-23.6 %), allocs (memcheck) 18,083 -> 12,740 (-29.5 %); logic an_lra_pivot_past_i64_resumes_in_bigint Ir 15,477,701 -> 13,246,805 (-14.4 %), allocs 35,244 -> 25,934 (-26.4 %).
Fixes: #2824
Pushed: local 5686dd296b7574ee31f49e7ccff824774e116615
Tests: bigint_small_values (recorded before the change, passes after), the 9 bigint* and tethers_narrate_consuming_twins programs of tests/compiler green; packages/logic 54 passed; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: `use std::bigint` / `fn main() throws { let a = bigint::BigInt::of(1); println(a.compare(bigint::BigInt::of(2)) == Ordering::Less) }` (scripts/probe.nika, target/fast/nikaia at HEAD) stops at NK1343 "Rustc output: method `compare` is private", should print true (the checker accepts it; Part I Ord's compare is callable): the emitter writes an impl Ord's compare as a private inherent fn (bigint.rs `impl BigInt { fn compare(&self, ..) }`), so a caller outside the crate that declares the type cannot reach it; suspected crates/nikaia-std/src/compiler/emit_item.nika, the inherent twin of a trait impl's method is emitted without pub (check: the same call on a type of a dependency package)
Needs: none
Changelog: BigInt values of one digit live without a heap buffer: BigInt::of, and add, sub, mul, div_rem, gcd and compare on small numbers allocate nothing; the pidigits spigot runs 23.6 % fewer instructions and 29.5 % fewer allocations, the LRA pivot past i64 test 14.4 % and 26.4 %
Issue: complete
Friction: none
Disk freed: none (project-tests cache 1.8G, disk 9.4G free, no new entry over 100 MB; scratch projects in the scratchpad only)
Reviewed: 6d4113b3031faaacdc525fc1b132394ad3aa7d7ae18763ec5130772890362384
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
