1. **Most time:** three build cycles of about 10 minutes each. The second was needed because I found only after building that a `captures` group's positions are not followed to the searched text (NK1214). Before that build I had probed only `find`, not a scanning loop over `captures`.
2. **Looked up:** how a `std` method's option default reaches Rust (`check_fallible.nika` `method_options`, written into the call as literal text); the special branch for `str::find` in `emit_core_calls.nika`; the position checks in `check_core_places.nika` (`check_pos_text_of`, `check_pos_call`); and the call syntax `re.find(s; from: p)` with `;`, not `,`. The brief could have named those three files.
3. **Checks:** fails-before on `$NIKAIA_OLD`, the regex/position/method_option filters, `it contracts::`, clippy on nikaia-std, `pre-push`. Wasted: one `--bless` attempt, which does not write a `.stderr` for a failing test, and one `nikaia fmt` that reformatted about 50 lines I hadn't touched.
4. **Change:** builder.md's probe-matrix rule should say that a feature with an option default the old binary lacks (here `from:`) is probed only after one build, so plan for at least two cycles.
5. **What the issue lacked:**
   - `knowledge: Core | a std method option's default is pasted into the Rust call as literal text, so a default that names a parameter (\`s.start()\`) needs its own lowering.`
   - `rules-gap: the issue did not say that a position taken from a regex group must be followed to the searched text (D5), which a search-from-the-previous-end test needs.`
6. Facts:
   - `Fact: Probes | a std method's option is written after \`;\` (\`re.find(s; from: p)\`); with \`,\` it is a parse error.`
   - `Fact: Core | \`nikaia test --bless\` writes no \`.stderr\` for a program the checker refuses; write it from \`nikaia check F.nika 2>&1\`.`
   - `Fact: Core | \`nikaia fmt\` of check_core_places.nika (2026-12-18, 01640ef24) re-indents about 50 untouched lines (bodies of multi-line \`if\` conditions), so commit only your hunk.`
7. Topic facts:
   - `Fact: Regex | std::regex is crates/nikaia-std/src/regex.rs plus the \`regex::\` entries in std.contracts; position tracking for its results is in check_core_places.nika \`check_pos_text_of\` and \`check_pos_call\`.`
   - `Fact: Regex | \`nikaia test --both-settings --filter regex\` in tests/compiler runs 13 programs, all green at 169e9c1e (2026-12-18).`
