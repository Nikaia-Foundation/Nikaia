Result: partial
Files: crates/unsafe/task-block/src/text.rs crates/nikaia-std/src/index.rs
Commit: A given cut keeps its part in place instead of copying it out
Body: Rust (approved for #1589): new `Text::keep_only` (task-block text.rs) truncates and drains in place; `GivenText for Text::given` (index.rs) calls it, where `drain(..start)` copied the drained head into a new Text, so every given cut allocated once. 100k given cuts (`tail_of(keep line)`, cut grown and returned): 300,041 allocs / 16.0 MB / 670M Ir before, 200,041 / 12.0 MB / 516M after (memcheck, callgrind).
Part: #1589
Tests: tests/compiler filters cut 18, trim 4, given 38, text_ 140, changed 28, replace 7 ok --both-settings; task-block unit tests 21 ok, its clippy clean; cargo fmt, clippy --all-targets clean; lower-std fixpoint, lowered/ unchanged; no regression test: the fix only changes allocation counts, measured above
Gate: green
Deviation: the D2 shrink was built at the cut (`given_cut_kept`, escape analysis `escaping_text_of`, test `a_changed_cut_that_leaves_is_shrunk`) and taken out: it shrinks before a following `+= "!"`, which then reallocates, 400,041 allocs / 733M Ir vs 200,041 / 516M without; the shrink belongs where the text leaves (return, push, field store, tail value), not at the cut
Found:
Needs: supervisor decision: ADR-text-reuse-1 D5 names no ledger key or place for a given cut (ledger row and LSP hint), Part III 13.5 neither; no decision yet
Changelog: A cut, trim or replace on text nobody reads afterwards no longer copies the kept part: 100k given cuts drop from 300k to 200k allocations and 23 % fewer instructions.
Issue: #1589 is fine by docs/issues.md; still left: the D2 shrink at the escape site (emitter wraps the returned/pushed/stored name in a shrink when it holds a given cut), D2 for a changed cut pushed into an owned slot (needs the tier pass and keep plan to treat a givable cut as owned, no tether), D5
Comment: #1589 run 6: given cut no longer copies its part (Text::keep_only): 100k cuts 300,041 -> 200,041 allocs, 670M -> 516M Ir. Shrinking at the cut was tried and regressed (400,041 allocs, 733M Ir: the shrunk buffer reallocates on the next `+=`); the shrink must be emitted where the name leaves. An escape analysis for that (names returned, pushed via puts_its_argument, stored into a non-variable place, or the last value) was written in check_function.nika as `escaping_text_of` and works; the next run can reuse that shape and mark the escape-site node, not the cut node.
Friction: running `cargo test --manifest-path crates/unsafe/task-block/Cargo.toml` rewrites that crate's Cargo.lock (winnow-grammar rev 80aed5c -> e1dd687), a file nobody means to change; left uncommitted
Disk freed: scratch builds removed; target/nikaia-project-tests 1.9G, / 13G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 5e4dbd3886632238c0a3bba2f922f97b3d32bc5e5c1969c5bc5550c0568bcffd
Pushed: local 7f830244bab6924f45d8f04341f056bfc390737c
Supervisor: 2026-11-19: accepted; the rest (the D2 shrink at the escape site, D2 for a changed cut pushed into an owned slot) goes to run7, D5 waits for its decision (#2278)
