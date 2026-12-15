1. **Most cost:** the first `tests/page-examples` run failed with `no such file or directory: nikaia`. The examples program starts `nikaia` from PATH, so I had to rerun it with `target/fast` put first on PATH. That one wasted run, of a few minutes, was the biggest loss.
2. **Looked up:** how the page-examples check works. It is the `EXPECTED.txt` baseline, the examples on a page are numbered in order, and a new block in the middle shifts the numbers after it, so the baseline must be re-recorded. I also looked up whether `NK1308` is built (it is: a warning by default, `raw-sinks = "warn"`) and read ADR-raw-sinks-1 D1-D4 for the tile text.
3. **Checks:** the page-examples run (needed, it gave the new baseline) and `pre-push.nika` with both files staged (needed). The first page-examples run, without PATH, was wasted. I skipped the build, clippy and `lower-std`, since no Rust or `.nika` changed.
4. **Change that saves the most:** a website issue's brief should say that a new `language-nika` block means re-recording with `cd tests/page-examples && PATH=$PWD/../../target/fast:$PATH nikaia run > EXPECTED.txt`.
5. **What the issue lacked:**
   - `knowledge: Scripts | adding a language-nika block to a page changes tests/page-examples/EXPECTED.txt, which is re-recorded and committed with the page.`
   - `rules-gap: the issue did not say that NK1308 is already a warning by default, which decides how the tile describes today's behaviour.`
6. **Traps:**
   - `Fact: Scripts | tests/page-examples' own program starts nikaia from PATH; run it as PATH=/home/user/Nikaia/target/fast:$PATH nikaia run > EXPECTED.txt, or it ends with "no such file or directory: nikaia".`
   - `Fact: Scripts | only <code class="language-nika"> blocks are page examples; a language-toml block or a pre class="diagnostic" block is not counted in EXPECTED.txt.`
7. **Work area:**
   - `Fact: Website | website/safe/index.html tiles use the chips safe-chip-run (Specified, not built yet) and safe-chip-build; a tile's ADR link is {{ "/docs/specification/adr/adr-NAME.html" | relative_url }}, and pre-push page-examples was green on 2026-11-21, commit 0b0bc4f2.`
