1. **Most cost:** getting the probe to run under Kani at all. Four tries failed before the right layout: a `main` with no test, a `test` block (ran without Kani), an empty `src/`, then `tools/kani.nika` hiding the real error. That was about 8 turns and 3 short runs before the first real CBMC verdict.
2. **Looked up:** how `nikaia test --kani` finds programs (`tools/kani.nika` header), the `cargo kani` flags in `project_drive.nika`, and where the generated crate sits (`/root/.cache/nikaia/test-places/.../kani-crate`). The earlier commit message named the probe but not its package layout.
3. **Checks:**
   - Useful: Kani on the probe (196 s, OOM), the direct `cargo kani` rerun (it showed the unwinds), the Ok-only settling run (284 s), clippy and check of nikaia-std, fmt, pre-push.
   - Wasted: the first two `nikaia test --kani` runs (wrong layout) and the `tools/kani.nika` run (its "failed: running 1 test" line said nothing).
4. **Brief change:** give the Kani probe as a ready package: `nikaia.toml`, `src/lib.nika` with a stub, `tests/shown.nika` + `shown.stdout`, the command `nikaia test --kani --project .` under `ulimit -v 7812500`, and how to see CBMC's output (`cargo kani` on `build/kani-crate` without `--output-format terse`).
5. **What the issue lacked:**
   - `knowledge: Core | a Kani probe is a test program under tests/ with a .stdout in a package whose src/ holds at least one .nika file; a test block in src/ runs without Kani.`
   - `broke I5`: the probe is given as a snippet without the package layout or command that runs it.
   - Otherwise `complete`: item 4 foresaw this outcome.
6. Facts for the next builder:
   - `Fact: Core | nikaia test --kani hides CBMC's output (terse); to see unwinds and "Out of memory", rerun cargo kani --manifest-path <build>/kani-crate/Cargo.toml --target-dir <build>/kani-target -Z function-contracts -Z loop-contracts -Z stubbing -Z unstable-options --cbmc-args $(cat cbmc-args).`
   - `Fact: Core | tools/kani.nika reports a failed program by its first output line ("running 1 test"), not the error; run nikaia test --kani in the package to read it.`
7. Facts for the Kani work area:
   - `Fact: Kani mode | stdout's kani arms are in crates/nikaia-std/src/io.rs (KaniOut, descriptor_taken, stdout_is_terminal, Fd::write's cfg(kani) arm); generated harness crates sit under /root/.cache/nikaia/test-places/<hash>/0-<name>/project/target/nikaia/build/kani-crate.`
   - `Fact: Kani mode | 2026-12-21, commit 2f08eb48: probe shown(4) with Fd::write arm Ok|Err(Other): CBMC Out of memory under ulimit -v 7812500 at 196 s, after io::Error drop recursion unwound to 17-18; with the arm cut to Ok(()) only: verified in 284 s.`
