1. **Most cost.** Getting formatted `println` back to its old cost after the buffer moved into a thread-local window took the most turns. It took seven designs, each needing probe builds and callgrind runs on five probes. The final fix was small: `put_in` now stores its new end before the memcpy, which saves the three saved registers. That took `fmt64` from 392.0M to 380.0M Ir.
2. **Looked up.** I had to find ADR-218 D4's table, the README layout of `crates/unsafe/joined-borrow`, the four checks, and that `scripts/check-unsafe-crates.sh` globs `crates/unsafe/*`. I also read ADR-output-buffering-v1 D5/D6 to see which paths must keep the order.
3. **Checks.**
   - Useful: the crate's test, clippy and miri (both models), callgrind with `--inclusive=yes` (it showed that `main` itself was within 420 Ir of the reference), the `--filter stdout/print/whole` programs and pre-push.
   - Wasted: two reshapes of the flush path (an explicit `emptied` and a two-arm `writev`), each +20K to +30K Ir from changed inlining.
   - Not mine: one flaky `--both-settings` mismatch in a bounds test, which passed on rerun.
4. **One change to the brief.** List the formatted and mixed probes, with their old figures, as costs that must not get worse. Also say to compare `main`'s inclusive Ir as well as the program total, since the runtime's start differs from a bare Rust reference.
5. **What the issue lacked.**
   - `broke I5`: it had no figures to protect for formatted `println` (fmt64) or for a mix of formatted and bytes prints.
   - `knowledge: Core | callgrind's program total includes the Nikaia runtime's start (about +2.5K Ir over a bare Rust main), so compare main inclusive for a per-call target.`
6. **Traps.**
   - `Fact: Core | a commit by another agent can land in a file you are editing mid-run; before commit.nika compare HEAD's file with your starting copy (git log BASE..HEAD -- FILE).`
   - `Fact: Lowering | in hot std Rust, a store after a memcpy call keeps registers across the call (+1 to 3 Ir per call); store first, copy last.`
7. **Next builder in this area (Standard output performance).**
   - `Fact: Standard output performance | files are crates/nikaia-std/src/io.rs (WINDOW, out_mine, out_window_full) and crates/unsafe/byte-window; build probes from the scratch [build] LTO table and measure with callgrind, NIKAIA_RUNTIME_CONFIG blocking, stdout piped.`
   - `Fact: Standard output performance | 2026-12-14 ed37c366: bytes64 18,605,497 (ref64c 18,602,979), text64 19,604,535, big 494,871 (refbig 474,588), fmt64 380,042,248, mixed 197,325,043 Ir.`
   - `Fact: Standard output performance | 2026-12-14 ed37c366: item 3 of #3838 (the whole fast path) is still open, waiting on #3835, #3836 and #3837.`
