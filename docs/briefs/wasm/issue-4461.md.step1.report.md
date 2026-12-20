Result: partial
Files: tests/compiler/tests/wasm_library_vcf_in_a_browser.nika tests/compiler/tests/wasm_library_vcf_in_a_browser.stdout
Commit: test: the VCF checker of the web-library guide counts a dropped file in headless Chromium
Part: #4461
Body: The test reads the library and the page code from guide/web-library.md itself, serves them with a small node server, opens the page in Chromium through Playwright, drops a VCF of 2 headers and 200,000 records (a ninth short) onto the guide's handler, feeds it again in 7-byte chunks, and prints the native build's counts beside them; all three say what the guide prints.
Reviewed: 923dbafa79741034639051501123502f8d1584d20ea46e0f27362afc6338e0c7
Pushed: local 33c1ac0b03860a015662a932dc07c0ecf6495993
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
