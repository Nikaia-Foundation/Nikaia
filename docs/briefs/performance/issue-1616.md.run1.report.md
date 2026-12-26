Result: blocked
Files: none
Commit: none
Body: Stopped before the first edit. Mandelbrot's output is a binary PBM image (the "P4\nN N\n" header, then N*N/8 packed bytes, most of them not UTF-8), and Nikaia has no way to write bytes to standard output: ADR-019 D6 keeps output to print/println and says "Binary output is the open half, not decided here"; no later ADR or Part I-III section decides it (searched docs/specification for binary output, Bytes on stdout, io::write). Writing through fs::open("/dev/stdout") would route around the gap, so nothing was built. The fastest Rust entry is Rust #4 (0.95 s, https://benchmarksgame-team.pages.debian.net/benchmarksgame/program/mandelbrot-rust-4.html): F64x8 as a plain [f64; 8] array with operator impls, autovectorised, no explicit SIMD, rayon over rows, 49 iterations with a divergence check every 4 and only while the previous byte was 0; so the Nikaia "for speed" row can use simd::Fixed[f64, 8] and no second Rust row is needed. Once the decision is built, the run is: benches/game/mandelbrot/main.nika (per pixel, 50 iterations, break at |z|²>4, 8 bits packed into a u8), speed.nika (8 lanes), rust-4.rs copied with header, a Game entry in game.nika (rayon, RAYON_NUM_THREADS=1 row), outputs compared with cmp.
Pushed: none
Tests: none run beyond probes on the before binary (target/fast/nikaia at HEAD 8d2e6a88, copied to the scratchpad); nothing committed.
Gate: green
Deviation: none
Found: Nikaia has no form to write bytes to standard output (no decision yet: ADR-019 D6 "Binary output is the open half, not decided here"); probe `fn main() throws {\n\tlet mut v: Vec[u8] = []\n\tv.push(200 as u8)\n\tv.push(10 as u8)\n\tlet b = Bytes(v)\n\tprint(b)\n}` run with `nikaia run a.nika` gives NK1343 internal error (rustc: `nikaia_std::bytes::Bytes` doesn't implement `std::fmt::Display`); expected: the two bytes 0310 012 on stdout through whatever form is decided (print/print of Bytes, or an io::write); blocks benches/game mandelbrot (#1616) and later reverse-complement's and fasta's byte output (#1611); std has the Rust pieces already (fs.rs FilePath print writes raw bytes with std::io::stdout().lock().write_all).
Found: the checker accepts `print(Bytes(v))`, `println(Bytes(v))` and `print(f"{Bytes(v)}")` and rustc then refuses the lowered code: NK1343 "Internal compiler error", note "`nikaia_std::bytes::Bytes` doesn't implement `std::fmt::Display`" (probe `fn main() throws {\n\tlet mut v: Vec[u8] = []\n\tv.push(200 as u8)\n\tprint(f"P4\n{v.len()}\n")\n\tprintln(Bytes(v))\n}`, `nikaia run b.nika`, binary at HEAD 8d2e6a88); expected either the bytes (if the binary-output decision makes print take Bytes) or a checker refusal with an NK code naming the type, never NK1343 (its own help says the checker should not have accepted it); no decision yet, since which of the two depends on the decision above; suspected site: the print argument check in the checker's prelude call typing (cause not traced).
Needs: supervisor decision: how a program writes bytes to standard output (ADR-019 D6's open half), e.g. print/println taking Bytes, or a std::io write of Bytes; then #1616 can be built.
Changelog: none
Issue: rules-gap: #1616 and #1611 name "byte output" as what mandelbrot measures but neither checked that Nikaia can write bytes to stdout (ADR-019 D6 leaves it undecided); a pre-flight probe in the issue would have filed the decision first (I-rule on probes before ready)
Owner: none
Comment: #1611 mandelbrot (#1616) is blocked: binary PBM output needs bytes on standard output, which ADR-019 D6 leaves undecided; reverse-complement and fasta will meet the same gap. Fastest Rust entry is Rust #4, no explicit SIMD.
Friction: none
Disk freed: none (target/nikaia-project-tests 843M, / 17G free; no cache entries created)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
