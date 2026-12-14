1. **Most turns:** finding out whether Nikaia can write bytes to stdout at all. I grepped `io.rs` and `fs.rs`, ran three `print(Bytes)` probes and searched the ADRs before ADR-019 D6 settled it. Two early turns went to `cd $S` with `S` unset, and one to a bare `nikaia` that isn't on PATH.
2. **Looked up:** ADR-019 D6 ("binary output is the open half"); that std has no byte write to stdout (`fs::Path::print` is the only raw stdout write, and it is internal); that `Bytes(v)` takes a `Vec[u8]` and has no `push`; which Rust mandelbrot entry is fastest (Rust #4, no explicit SIMD).
3. **Checks run:** the `print(Bytes)` probes (needed), the ADR grep (needed), and fetching the Rust entries (useful for the next run). Reading `game.nika` and spectral-norm's `main.nika` in full was wasted once the run was blocked.
4. **One change:** the issue lists the I/O forms its program needs ("byte output"). A probe of each on `develop` before it is marked `ready` would have caught this as a decision first, without a builder run.
5. **What the issue lacked:**
   - `rules-gap`: it names "byte output" but no probe that Nikaia can do it; no rule asks for a probe of each capability an issue's program needs.
   - `rules-gap`: #1611 lists fasta and reverse-complement too, and both need the same undecided form; nothing records that dependency.
6. **Traps for the next builder:**
   - Fact: Core | Nikaia cannot write bytes to stdout (ADR-019 D6 leaves it undecided), and `print(Bytes)` passes the checker but fails as NK1343; a program with binary output is blocked until it is decided.
   - Fact: Core | `nikaia` is not on PATH here; call `target/fast/nikaia run scripts/syntax.nika` and the other scripts by that path.
   - Fact: Core | `cd` into the scratchpad resets the shell to the repo; write absolute scratchpad paths in every command.
