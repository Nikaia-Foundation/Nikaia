1. **Most cost:** almost nothing. Two probes and three greps showed the issue can't go ahead, so the run ended in about 8 turns.
2. **Looked up:** I had to find out that `shuffle_with` (ADR-377 D12) is not built anywhere. I also had to find where the check lives: `crates/nikaia-compiler/src/check_simd.nika`, not the `crates/nikaia-std/src/compiler/` path the issue gives. And D16's text, in `docs/specification/adr/adr-377.md`.
3. **Checks run:**
   - The issue's own probe on a `Fixed[f64, 4]` `shuffle` (it is refused, as the issue says).
   - A `shuffle_with` probe on `Fixed[u32, 4]`; this one decided the run.
   - A grep for `shuffle_with` across the repository.
   - The disk check at the end.

   None of these was wasted.
4. **One change:** the driver should not queue an issue whose *To build* items call a method the compiler reports as "in no declaration". Simpler still: the supervisor's decision step should check that each form its ADR extends is already built, before it marks the issue `ready`.
5. **What the issue lacked:**
   - `wrong I7`: it says "`shuffle_with` (#3059) is integer-only too". In fact `shuffle_with` exists on no lane type: it is #3059's open build, not a refusal on float lanes.
   - `broke I4`: the dependency on #3059 is not written as `Needs #3059`. Only that line would have kept the driver from queuing this issue.
   - `wrong I8`: the path `crates/nikaia-std/src/compiler/check_simd.nika` is stale. The file is `crates/nikaia-compiler/src/check_simd.nika` (moved in #3660).
6. **Traps for the next builder:**
   - `Fact: Core | Paths in issues filed before #3660 that name crates/nikaia-std/src/compiler/*.nika now live in crates/nikaia-compiler/src/*.nika.`
   - `Fact: Probes | simd's shuffle_with (ADR-377 D12) is unbuilt on every lane type as of 2026-12-15 (0d2966e61); its build is #3059, and crates/nikaia-std/src/simd.rs has only Fixed::shuffle taking Fixed<u8, N> indices.`
7. **Work area:**
   - `Fact: SIMD | The float-lane refusal list is check_simd_integer_only in crates/nikaia-compiler/src/check_simd.nika (where shuffle is refused on float lanes), the shuffle checks for NK1298 are a_shuffle_out_of_lanes in the same file, and the runtime is crates/nikaia-std/src/simd.rs Fixed::shuffle; checked 2026-12-15 at 0d2966e61.`
