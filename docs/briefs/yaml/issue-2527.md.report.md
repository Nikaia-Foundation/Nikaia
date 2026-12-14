Result: done
Files: benches/brc/cut/README.md benches/brc/cut/pos.nika benches/brc/cut/bytes.nika benches/brc/cut/find.nika benches/brc/cut/base.nika
Commit: benches/brc/cut: the 1BRC row cut by text::Pos counts 86 instructions a row, bytes[..].text() 225
Body: callgrind --branch-sim=yes, release projects (opt-level 3, codegen-units 1, brc.nika's checks and optimization), user-pool 1, the same input of 100 000 rows of 13 bytes, the same output 700000 400000, at b74bb3ff8. Whole process: base (input read as text only) 1,015,584 Ir; find (the search alone) 9,114,607; pos (find(...; from: p) + between) 9,614,590; bytes (the same search, p.bytes(), the NK1302 bounds guard, t.bytes[k..<e].text()) 23,516,914. Per row minus base: search 81.0, cut by Pos 86.0 (the two cuts add 5.0, both lowered to proven::text_cut), bytes[..].text() 225.0 (adds 144.0: in that build text::find is not inlined, 13,800,033 Ir out of line, 138.0 a row, and main's 87.0 hold the guard, the bounds checks and two UTF-8 checks a row). Mispredicts 8,169 / 8,175 / 8,181. Figures and method in benches/brc/cut/README.md.
Fixes: #2527
Tests: nikaia test --filter corpus_shares_one_undecided (with the new files tracked) ok; nikaia check --sharing --tethers on the four files: no error, nothing tethered; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I5: Done when asks a Found line "where the cut by Pos costs more" without saying against which figure or tolerance; it costs less here (86 against 225 Ir a row), so none is given
Owner: none
Comment: none
Friction: none
Disk freed: scratch project builds removed; target/nikaia-project-tests 4.8G, / 5.9G free; entries over 100 MB newer than the brief: rlib/df8bcfe6 727M, rlib/af187e66 378M, yaml-facade/debug 2793M, rust-library-user/a9ddb3d8 882M (the corpus test and other sessions)
Reviewed: 99bb79a41ea601e9ddc34d3b82113f2d5465287387165759cf05949136281742
Pushed: local b84d3b8278e4261b4da969aa1251c2f4a42e52e2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
