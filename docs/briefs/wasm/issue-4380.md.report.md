Result: done
Files: crates/unsafe/host-io/src/lib.rs crates/unsafe/host-io/README.md crates/nikaia-std/src/io.rs crates/nikaia-std/src/rt/hosted.rs crates/nikaia-compiler/src/cexport.nika crates/nikaia-compiler/src/cexport_wasm_js.nika crates/nikaia-compiler/src/cexport_wasm_js_text.nika crates/nikaia-compiler/src/check_extern.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js_text.rs crates/nikaia-compiler/src/lowered/check_extern.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/wasm_library_prints.nika tests/compiler/tests/wasm_library_prints.stdout tests/compiler/tests/wasm_entry_point_that_prints_is_refused.nika tests/compiler/tests/wasm_entry_point_that_prints_is_refused.stdout tests/compiler/tests/wasm_entry_point_that_reads_stdin_is_refused.nika tests/compiler/tests/wasm_entry_point_that_reads_stdin_is_refused.stdout tests/compiler/tests/wasm_entry_point_that_touches_a_file.nika tests/compiler/tests/wasm_entry_point_that_touches_a_file.stdout
Commit: WebAssembly: a library prints to the console through env.nikaia_write
Body: On wasm32-unknown the output buffer and stderr write through the synchronous import env.nikaia_write(stream, at, len) (host-io, ADR-platform-layer-v1), set only by the print functions, so a library that never prints imports none; Auto is by line there; a sync entry point empties stdout on return (rt::hosted::Returning), the executor after run(); the .js keeps one pending line per stream for console.log/console.error, writes the rest when the call returns or its Promise settles, and load(source, { stdout, stderr }) takes collectors (in the .d.ts too); NK1404 keeps refusing stdin; spec 15.3, 17.1, 17.2.
Fixes: #4380
Tests: wasm_library_prints new, passes under node (both settings), FAILED on 88f3deb05 (NK1404 on greet/bare); all 17 --filter wasm_ green (wasm_library_exports_its_entry_points unchanged, only env.nikaia_random); native --filter stdout 11, buffer 30, print 32 green; clippy, fmt, check-unsafe-crates host-io, pre-push green
Gate: green
Deviation: wasm_entry_point_that_prints_is_refused renamed wasm_entry_point_that_reads_stdin_is_refused (stdin case refused, println case builds) and nikaia-fmt'ed; wasm_entry_point_that_touches_a_file's stdout-through-a-function case now reads stdin, same intent
Found: none
Needs: none
Changelog: WebAssembly libraries print: print/println reach console.log, eprint/eprintln console.error, a line at a time, or the stdout/stderr functions given to load(); standard input stays refused (NK1404).
Issue: broke I4: the probe `pub extern fn greet(name: String) { println(...) }` does not compile as written: printing needs `throws` (NK2605) and an extern entry takes `ref String`
Owner: none
Comment: #557 Rust added by #4380: wasm32-unknown cfg paths in nikaia-std io.rs (HostErr, host_write, wasm Fd::write, stdout_is_terminal) and rt/hosted.rs (Returning, out_point after run) under the async-v6 exception; import env.nikaia_write in crates/unsafe/host-io under ADR-platform-layer-v1
Friction: commit.nika could not update the shared index (index.lock held), left the committed files staged with the old blobs; cleared with git restore --staged on my files only
Disk freed: none; target/nikaia-project-tests 1.3G, / 31G free, no new cache entry over 100 MB
Reviewed: c46df61da61bd131ec8e04fe93661edbd7be286e9c18c9e96dab67d3ba0a802d
Pushed: local 0a4058de40bfd78c0ee78392887b877d4400cb99
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
