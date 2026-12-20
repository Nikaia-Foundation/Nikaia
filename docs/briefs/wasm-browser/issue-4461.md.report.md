Result: done
Files: tests/compiler/tests/wasm_library_files_in_a_browser.nika tests/compiler/tests/wasm_library_files_in_a_browser.stdout
Commit: A WebAssembly library reads and writes the browser's real OPFS
Fixes: #4461
Body: Two browser tests drive headless Chromium through Playwright from a driver `.cjs` the test writes (a node static server, `chromium.launch()`, the page's log printed). `wasm_library_vcf_in_a_browser` builds the manifest, library and page code taken from `guide/web-library.md` at run time, drops a 3,002-line VCF onto the guide's `#drop` (a real `File` from `setInputFiles`), and also reads it through a BYOB reader of `File.stream()` at 7 bytes a read; both give `2 header lines, 3000 records, 333 short`, as the native build of the guide's `Counts` over stdin does. `wasm_library_files_in_a_browser` loads the library of the node file test with no `storage`: write, append, size, replace, `ENOENT` for a missing file, `CK_E_IO_OUTSIDE` for `../x`, and the origin's OPFS then holds `notes/a.txt` reading `new`. The guide and `cexport_wasm_js_text.nika` needed no change: nothing failed in the browser.
Tests: both new tests pass under `nikaia test --filter` (Chrome 158 via Playwright); with NODE_PATH unset each prints the one line `skipped: Playwright is not installed`; pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Two tests now run a WebAssembly library in headless Chromium: the VCF checker of the web-library guide, as the guide prints it, over `File.stream()`, and `fs::read`/`fs::write` over the browser's real origin private file system.
Issue: rules-gap: the suite on CI has no Playwright (no `.github` workflow installs it), so in CI both tests print the skip line and fail against their `.stdout`, exactly as *Files and limits* asks; a CI step `npm i -g playwright` (Chrome is on the runners) or a skip mechanism in `nikaia test` is needed, which is a decision the issue did not take
Comment: #111 The VCF checker of guide/web-library.md and fs::read/fs::write over OPFS now run in headless Chromium (tests wasm_library_vcf_in_a_browser, wasm_library_files_in_a_browser); no defect showed in the browser.
Friction: none
Disk freed: none (target/nikaia-project-tests absent, no entry over 100 MB; / has 53G free of 252G)
Reviewed: 27a4e64446831832b1dd2f7570d2e60a2381b46a783774e89f0e424a246b479d
Pushed: local f843e62f9f84a73608a0c1a6203ddb31a0f54bab
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwsFJPJE6zGq8tc4Ng
