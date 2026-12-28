Result: done
Files: tools/bench-history.nika website/assets/css/nikaia.css website/research/performance/index.md tests/compiler/tests/bench_history_marks.nika tests/compiler/tests/bench_history_marks.stdout tests/compiler/tests/bench_history_page.stdout
Commit: The performance page's chart has a small panel per problem on a scale that spans its ratios, and its tables mark where Nikaia wins or loses
Body: tools/bench-history.nika page: the x axis runs from the first day in the 30-day window that holds a row to the newest (one day: the middle); one panel per suite and case, three to a row under a suite header with the legend, two lines (dashed first/checks-on/1 unit/z3 in blue, solid speed/checks-off/16 units/cvc5 in orange, both with a dark-scheme value in the SVG's own <style>); each panel's log scale spans floor..ceil of its log2 ratios with 1 always inside, the 1 line dark and labelled "as fast as Rust"; a two-day line is a <path>, a one-day line a larger marker, the newest ratio written beside each line's end. table.md's tables are HTML <table class="bench">, a Nikaia ratio's cell bench-win (<0.98), bench-loss (>1.02) or bench-even; a Rust program's ratio stays plain. nikaia.css: tokens --nk-win-bg / --nk-loss-bg in every theme, and the cell rules. The performance page explains what a ratio is, what each suite counts against and that it is one count a day on x86-64-v3. The SVG is shown as <img>, so its dark colours follow the reader's OS scheme, not the site's theme switch.
Fixes: #3475
Tests: new tests/compiler/tests/bench_history_marks (two days, ratios 0.30 and 40.00, a one-day case) passes --both-settings; bench_history_page re-blessed to the new SVG and HTML and passes; fails before: the same history through HEAD's tool gives no <path>, both lines at x 639-660 clipped to y 280 and y 40, and no bench-win cell; pre-push green.
Gate: green
Deviation: item 5's "named per row": the Benchmarks Game rows do not name their Rust entry, since history.tsv holds only the variant `rust` and its format may not change; the page's text links the benches/game table, which names each entry. Item 3's "readable when the owner says so" waits for the published page (no SVG renderer here to look at it).
Found: none
Needs: none
Changelog: The performance page draws a small panel per problem whose axes follow its data (no clipped point, a line from two days on), and its tables set Nikaia's ratios below 1 on green and above 1 on red.
Issue: complete
Comment: #3404 the tables of tools/bench-history.nika are HTML now (table_head, word_cell, number_cell, marked_cell, plain_cell, table_end; classes bench, num, bench-win, bench-loss, bench-even, styled in website/assets/css/nikaia.css); the YAML, solver and 1BRC pages can reuse them.
Friction: no SVG renderer in the container (convert has no rsvg delegate, no cairosvg), so the chart was checked only as text.
Reviewed: 7d768182c52210fc67904918be211fadf15167cdb21368e594e46f031d341fd8
Pushed: local 8bd897e44bf1784b9856d29aa6d0ffccc6960a29
Disk freed: none (target/nikaia-project-tests 2.7G, / 5.7G free; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-08: auto-accepted (Result/Deviation as written)
