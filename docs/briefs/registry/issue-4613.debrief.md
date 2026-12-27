1. **Most cost:** `dsl html` with text from outside: links as `html::Raw`, the NK1308 refusals of `html::escape`, then NK1343 because `html::Render` had no impl for `block::Text`. Proving the new test red took two extra compiler builds (just under 2 min each). The registry tests at both settings took several minutes more.
2. **Looked up:** ADR-017 D1/D3 (no hole in a URL), ADR-raw-sinks-1 D2 (only `html::is_plain` proves a part), ADR-398 (`text::escape_control`), the 15 tests that list the tool's sources, action pins, Pagefind's component elements and `--pf-*` variables.
3. **Checks:** build, `lower-std`, clippy, `nikaia-std` unit tests, pre-push, warnings, `registry_*` and `publish_*` at both settings, Pagefind and Chromium by hand. Wasted: the `html::` unit filter matched 0 tests; clippy ran twice because `head` cut off its result; three test runs failed on slips in my own new tests.
4. **One change:** the brief should say that an outside address in a link needs `html::is_plain` and `html::Raw`, and that everything else goes through a hole.
5. **Issue lacked:**
   - `rules-gap`: item 4 needs `TOOLCHAIN` raised to a commit that already has `pages`, so the work takes at least two commits, in order.
   - `rules-gap`: the 15 tests whose `copy_tool` lists each source file of the tool.
   - `knowledge: Core | A link whose address comes from outside is an html::Raw guarded by html::is_plain, since a template refuses a hole in href.`
6. **Traps:**
   - `Fact: Core | html::Raw(html::escape(x)) with outside x draws NK1308 and, under warn, throws NotPlain at run time when x needed escaping.`
   - `Fact: Core | When piping a check through head, print its exit code separately, or its result is lost.`
7. **Same work area:**
   - `Fact: Registry | A new file in tools/registry/src must be added to copy_tool in every registry_* and publish_* test that copies the tool (17 tests, 2026-12-26, 6fa872e5).`
   - `Fact: Registry | TOOLCHAIN in check.yml, merge.yml and pages.yml must be the same full commit and have every command they call; registry_workflows_match checks only that they are the same.`
   - `Fact: Registry | Key files are tools/registry/src/{pages,search,workflows}.nika and tools/registry/workflows/; run nikaia test --both-settings --project tests/compiler --filter registry_ (13 green, 2026-12-26, before c16f317c was committed).`
   - `Fact: Registry | The workflows have never run on GitHub; only their text and the pages with Pagefind 1.6.0 in Chromium were checked (2026-12-26).`
