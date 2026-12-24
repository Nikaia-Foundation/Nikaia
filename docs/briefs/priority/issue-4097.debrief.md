1. **What cost the most:** the bootstrap rounds. I hit four lowering/checker defects one after another (an array literal in a variant, an array literal ending a grammar action, an array view not copied out, a proved index read as `&&[u8; N]`). Each one needed a lower-std → build → fixpoint cycle of 10–15 minutes. The worst: a broken `runtime/lowered/ip_address.rs` stopped the compiler from building at all, so I had to move the `std` additions aside and rebuild. Formatting cost time too: `nikaia fmt` rewrote other people's hunks, my `-U0` revert put them back in the wrong place, and I rebuilt three files from HEAD.
2. **What I had to look up:**
   - How a Nikaia type reaches `std`: `runtime/*.nika` items are glob-re-exported under `crate::runtime`.
   - That a `std` type's f-string hole needs a Rust `Display` impl.
   - That Part I refuses `u16`.
   - That a grammar entry refuses `Array[u8]` (NK1282), so `parse` takes `Bytes`.
   - That runtime `test` blocks run with `nikaia test --std --filter runtime::NAME`.
   - That the scrubber is checked out at `/home/user/siliconscaffolding/`.
3. **Checks:**
   - Useful: probes on the old binary, the fails-before runs on `$NIKAIA_OLD`, pre-push expectations (one red, caused by the contracts), clippy, the runtime tests, callgrind.
   - Wasted: `nikaia check` on a compiler file (it ran past 10 minutes and was killed), a second full expectations run (`--skip expectations` was ignored), and two cycles started on an unbuildable `std`.
   - The `std` commit is **not made**. Files, tests and both measurements are ready, but the scrubber copy fails because `net::IpAddr::parse(ref Bytes)` refuses a `Vec[u8]`, which Part I 2.6 says a lent `Bytes` takes. I was tracing that in `check_arguments.nika` when the run ended.
   - Someone else changed `check_reads.nika` on disk after my commit 5da11439; I left it alone.
4. **One change that would save the most:** builder.md should say that a new `runtime/*.nika` that needs a compiler fix must be kept out of the tree until the fixed compiler is built. Otherwise its broken lowered `.rs` blocks every build.
5. **What the issue lacked:**
   - wrong I4: item 3's `(IpAddr, u16)` uses a type Part I refuses. I hand the port back as `i64`.
   - wrong I4: ADR/issue `parse(text: Array[u8])` cannot be a grammar entry (NK1282), and a `Bytes` is not an `Array[u8]` (NK1102). `Bytes` covers every input they name.
   - broke I5: "a value known to be V4" was undefined. I built it for a receiver written as `net::IpAddr::V4(…)`.
   - rules-gap: measurement (ii) named the commit `798c6043`, which is a Nikaia pin, not a scrubber commit; the scrubber is at `4ddda98`.
   - knowledge: Grammar | a grammar entry takes only `String` or `Bytes`, never an `Array[u8]` view.
6. **Traps the next builder will meet:**
   - Fact: Core | Part I refuses `u16`, `i16` and `i8` outside SIMD lanes; a contract that hands one back gives a value no program can compare (NK1188).
   - Fact: Lowering | A `std` signature `ref Bytes` refuses a `Vec[u8]` argument that a user's lent `b: Bytes` accepts.
   - Fact: Core | `nikaia fmt` on `check_core_method.nika`, `check_reads.nika` and `check_function.nika` rewrites hunks outside your change; never revert them with `git apply -R --unidiff-zero`.
   - Fact: Tests and the gate | Runtime `test` blocks run with `target/fast/nikaia test --std --filter runtime::FILE`.
7. **For the next builder in this area (net / IpAddr):**
   - Fact: net / IpAddr | Files: `crates/nikaia-std/src/runtime/ip_address.nika`, `net.rs` (`peer_addr`, `From`, `Display`), the `net::IpAddr` entries in `std.contracts`, and `check_core_mask_width` (NK1401) in `check_core_method.nika`.
   - Fact: net / IpAddr | Callgrind, 2026-12-19, on 5da11439 plus the uncommitted `std`, 2,000 loopback accepts: `peer_addr` 168,000 Ir inclusive (84 per call) against `peer` 5,566,000 (2,783 per call); whole programs 6,541,369 against 13,379,330 Ir.
   - Fact: net / IpAddr | Scrubber tokens (`scripts/tokens.nika`, 2026-12-19): 4,100 → 2,664 after moving onto `net::IpAddr`. Not yet built: it waits on the `Vec[u8]` → `ref Bytes` defect.
