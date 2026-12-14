Result: partial; left: events scalars at 90.35 M Ir, not back to 86.75 M: two more instructions a character in the bench's own `escaped` loop are LLVM block layout (a `jle` plus a `jmp` to the next test, and a jump to a tail of len stores merged across the if/else arms), not Text::push's code; suspected the order of PlacedVec<u8, Address>'s fields after d9e348a50 (len now at offset 16, was 0), not settled
Files: crates/unsafe/task-block/src/text.rs tests/compiler/tests/a_text_pushed_wide_characters_into_growth_keeps_its_length.nika tests/compiler/tests/a_text_pushed_wide_characters_into_growth_keeps_its_length.stdout
Commit: task-block: Text::push_slow hands back the new length, so push adds no len_utf8 that LLVM merges with the fast path's len + 1
Body: Bisected without building old compilers: HEAD's generated bench.rs and yaml.rs (events.nika, opt 3 + LTO, overflow checks off, scalars.yaml of bench.nika at 10 MB) built against the runtime crates of other commits, same output (md5 a33ef2ff) each time: d9e348a50^ 86,751,651 Ir, d9e348a50 93,239,765, f31445bff 93,134,858, HEAD 92,174,340. So the rise is d9e348a50 (Collections keep no place; Text becomes PlacedVec<u8, Address>), traced; c62791140, f31445bff and 05bb5839e are not it. The whole rise is in lines::{closure#0} (44.93 M -> 50.70 M), i.e. `escaped`'s per-character `out.push(c)`: 23 instructions a character before, 26 after. One of the three was the slow path's `len + c.len_utf8()`, which LLVM shared with the fast path's `len + 1` (`mov $1,%eax; add %rax,%r15` and a jump); push_slow now returns (ptr, new length, capacity) and push writes that back: 92,174,429 -> 90,351,589 Ir on the real pipeline (nikaia build of events.nika with this tree), output unchanged. Text::push's fast path is unchanged.
Part: #3706
Pushed: local 9322f478c1e5652ddf5ba8c5f5752df872a87d19
Tests: nikaia test --both-settings --project tests/compiler --filter a_text_pushed_wide: ok (a correctness pin of push_slow's returned length, wide characters and growth from empty; it passes on the unfixed tree too, as the change is for cost, not output); cargo test -p task-block --lib text: 6 passed; cargo fmt --all --check, build, clippy: see Gate
Gate: green
Deviation: the known-defect test of I5a is not built: the defect is a cost, which no program's output shows; the test added pins push_slow's length, and the figure is in Body
Found: none
Needs: none
Changelog: Appending a character to a text adds no length computation after its out-of-line path, so a per-character loop costs one instruction less a character (yaml events bench on scalars, 2 % fewer instructions).
Issue: broke I5: the Found gave no expected figure from a run built the same way (86.85 M was 11936c0eb's own measurement, its build settings not named); of its four suspects only d9e348a50 moves the figure (86.75 -> 93.24 M with the same generated code)
Fact: yaml events bench | an A/B of the runtime alone, no old compiler: copy a program build's target/nikaia/build and gen/*.rs, point nikaia-std at a `git archive C crates Cargo.toml Cargo.lock` copy and the winnow-grammar rev at C's, cargo build with RUSTFLAGS='-C overflow-checks=off'; events scalars 2026-12-13: d9e348a50^ 86.75 M, d9e348a50 93.24 M, 1af9413cd 92.17 M, with this fix 90.35 M
Friction: none
Disk freed: 1.7 GB of scratch builds; target/nikaia-project-tests 4.2G, / 6.5G free, no new cache entry over 100 MB
Reviewed: 241db2d57c77df1a28705d2497d39debfe90b1fbecb3b5709539c3fd0314f933
Supervisor: 2026-12-14: accepted (9322f478 is on develop, 92.17 M -> 90.35 M; the rest to 86.75 M, the order of PlacedVec<u8, Address>'s fields after d9e348a50, goes to #3706 run2)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
