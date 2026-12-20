1. **What cost the most turns:** checking whether CI can run these tests at all. I read `suite.yml` and `rust-toolchain.toml` to see if CI has node, the wasm target and Playwright. The node and wasm parts were quick; Playwright was the open question. Writing and running the two tests went through without a hitch.
2. **What I looked up that the brief could have handed me:**
   - whether Playwright is installed (it is, through `NODE_PATH`, with Chrome 158 under `PLAYWRIGHT_BROWSERS_PATH`);
   - the variants of `fs::Root` (`Anywhere`, not `Cwd`);
   - the `root()` helper that tests use to find the repo;
   - how the `.js` loader treats `storage` and `fetch`.
3. **Checks run:** a Playwright launch probe, a probe that pulls the code blocks out of the guide, each test with `--bless`, a run without Playwright to see the skip line, and pre-push twice. I skipped `--both-settings`; the driver runs it. Nothing was wasted; pre-push's warnings came from its own NK1308.
4. **Change that would save the most:** the brief should say whether a skip line is allowed to fail on CI, or name the CI step that installs Playwright.
5. **What the issue lacked:**
   - `rules-gap`: the issue asks for a one-line skip where Playwright is missing, but `nikaia test` has no skip outcome, so that line fails against `.stdout` on CI, which has no Playwright.
   - `knowledge: Tests and the gate | Playwright works here via NODE_PATH and PLAYWRIGHT_BROWSERS_PATH=/opt/pw-browsers, and chromium.launch() starts Chrome 158 headless with no options.`
6. Fact: Tests and the gate | A test can take a guide page's code as it runs: find the first fenced block of a language in the page read under `fs::Root::Anywhere`, so the test proves the page as printed.
   Fact: Core | `fs::read_to_string(path, fs::Root::Cwd)` is NK1245, because there is no `Cwd` root; an absolute path takes `fs::Root::Anywhere`.
   Fact: Tests and the gate | In the error a wasm library rejects with, `message` carries trace lines ("raised below Nikaia…"), so a test should print only its first line.
7. Fact: WebAssembly browser | The driver is a `.cjs` the test writes: a `node:http` static server over `target/nikaia/c-library` (`.wasm` served as `application/wasm`), `chromium.launch()`, then wait on `window.done`/`window.ready` (tests `wasm_library_vcf_in_a_browser`, `wasm_library_files_in_a_browser`).
   Fact: WebAssembly browser | Each browser test takes about 33 s wall under `nikaia test --filter` (2026-12-20, a6ebe1ae).
   Fact: WebAssembly browser | A real `File.stream()` in Chrome 158 can be read 7 bytes at a time through `getReader({mode:'byob'})`, and a drop is simulated by dispatching a `DataTransfer` that holds a `setInputFiles` file (2026-12-20, a6ebe1ae).
