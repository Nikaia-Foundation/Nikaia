Result: done
Files: tests/compiler/tests/wasm_library_files_in_a_browser.nika tests/compiler/tests/wasm_library_files_in_a_browser.stdout
Commit: test: a WebAssembly library reads and writes files over the browser's OPFS in headless Chromium
Fixes: #4461
Body: The library of wasm_library_reads_and_writes_a_file.nika loaded with no storage in a page served by a small node server, opened in Chromium through Playwright: write, read back, append, replace, a missing read as ENOENT, and the file as the browser's own OPFS holds it.
Reviewed: 0a27cff0d25c62de29d4284dc09b565bf410fa338c6cebd2ec74b867b2d42a8c
Pushed: local fcb0ca8a6fbfa7db7bc357fab3a34ad814aac937
Tests: wasm_library_vcf_in_a_browser and wasm_library_files_in_a_browser pass under `nikaia test --filter` in Chromium 158 through Playwright (session's /opt/pw-browsers); with NODE_PATH= each prints `skipped: Playwright is not installed`, with PLAYWRIGHT_BROWSERS_PATH=/nonexistent `skipped: Playwright finds no Chromium`; pre-push green (warnings 0); no compiler change, so no fails-before run
Gate: green
Deviation: item 2's VCF is 2 headers and 200,000 records, a ninth short (the guide's own printed figure), not a small file, so the guide's handler gets the chunks Chromium cuts (it cut lines) and the guide's line is proved; the library and page code are read from guide/web-library.md at test time, not copied
Found: test infrastructure, no decision yet: the GitHub-hosted runners of the suite have no `playwright` npm package, so on CI both new tests print `skipped: Playwright is not installed` and fail against their `.stdout` (nikaia test has no skipped outcome; probe `node -e "require('playwright')"` on ubuntu-24.04 exits 1); either the suite job installs Playwright and launches the runner's preinstalled Chrome (`chromium.launch({ channel: 'chrome' })`), or `nikaia test` gets a way for a program to say it was skipped; suspected place: .github/workflows/suite.yml (test shards) or project_tests.nika
Needs: none
Changelog: Tests: a WebAssembly library runs in headless Chromium: the web-library guide's VCF checker counts a dropped file as natively, and fs::read/fs::write work over the browser's real OPFS
Issue: broke I9: *Files and limits* says CI without Playwright prints the one line, but a `.stdout` test that prints the skip line on CI fails there, and the issue says nothing of how CI gets Playwright or how a skip passes
Comment: #4338 fs::read, fs::write and fs::read_to_string run over Chromium's real origin private file system (tests/compiler/tests/wasm_library_files_in_a_browser.nika): write, append, replace and a missing read (ENOENT) behave as under node's stand-in
Friction: none
Disk freed: none; target/nikaia-project-tests 1.8G, / 23G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
