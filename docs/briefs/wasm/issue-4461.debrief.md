1. **Most cost:** working out how a test that prints a skip line can pass on CI. I looked at `project_tests.nika` (it has no skipped outcome), the workflows (GitHub-hosted runners) and the Kani stand-in precedent, and also tried Chrome's stderr console logging without Playwright, which got no output. That was about 8 turns. Writing and running the tests took about 10 turns; each browser test took about 1–1.5 minutes.
2. **Looked up:** where Playwright and Chromium live in the session (`NODE_PATH`, `PLAYWRIGHT_BROWSERS_PATH=/opt/pw-browsers`, `/usr/bin/google-chrome` wrapping `/opt/pw-browsers/chromium`), how a test finds the repository root (`current_main` four levels up), and the signature `fs::read_to_string(path, root)`. The brief could have named the environment variables.
3. **Checks:** both new tests under `nikaia test --filter`, a `--bless`, the skip paths (an empty `NODE_PATH`, a bad `PLAYWRIGHT_BROWSERS_PATH`), pre-push, and the commit dry runs. Wasted: the Chrome logging probe, and running pre-push a second time just to read its warning.
4. **One change:** a facts line saying that `nikaia test` has no skipped outcome, so a test that depends on a tool must find that tool on CI too, or a stand-in must replace it.
5. **What the issue lacked:**
   - `broke I9`: *Files and limits* says CI without Playwright prints the one line, but that line fails the `.stdout` there; the issue gives no way for CI to have Playwright or for a skip to pass.
   - `knowledge: Tests and the gate | nikaia test has no skipped result, so a tool missing on CI needs a stand-in (as the Kani test has) or an install in the CI job`.
6. **Traps:**
   - `Fact: Tests and the gate | Playwright loads only from a .cjs driver (require goes through NODE_PATH=/usr/local/lib/node_modules_global); an ESM import of 'playwright' does not find it.`
   - `Fact: Tests and the gate | A browser test needs a real 127.0.0.1 server: OPFS (navigator.storage.getDirectory) works only in a secure context, so page.route on a fake host does not serve it.`
   - `Fact: Core | A String handed to fs::write is moved; a second use needs .clone() (NK2105).`
7. **Work area (WebAssembly in the browser, new):**
   - `Fact: WebAssembly in the browser | tests/compiler/tests/wasm_library_files_in_a_browser.nika holds the reusable driver (a node static server plus Playwright, printing the page's console lines until it logs 'done'); one test takes about 65–90 s (2026-12-20, fcb0ca8a6).`
   - `Fact: WebAssembly in the browser | Chromium 158 runs OPFS createWritable, seek and append for the library's .js unchanged, and File.stream() chunks of a 7 MB file cut lines (2026-12-20, 33c1ac0b0).`
