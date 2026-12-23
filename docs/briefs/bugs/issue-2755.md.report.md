Result: done
Files: tests/compiler/tests/a_lent_pair_of_u32_pushed_is_copied.nika tests/compiler/tests/a_lent_pair_of_u32_pushed_is_copied.stdout
Commit: Pin #2755's probe: an element of a ref Vec[(u32, u32)], walked or indexed, pushed into a Vec[(u32, u32)] is copied out
Body: The Found's probe already prints 2 on develop 771d668ee; fixed by "A tuple whose parts all copy, handed by a for over a place or a lending walk, is the value" (602873161, Part of #2754: the for head copies a tuple of copies out, copied_view_bindings in check_core_stmt.nika). Before it (binary 6f5941d5991a) the probe gives error[NK1343] rustc "expected tuple `(_, _)`"; now "2 2" (ADR-387 D1). Test pins the issue's exact shapes (open-number list literal, iter() walk and index read).
Fixes: #2755
Tests: new a_lent_pair_of_u32_pushed_is_copied: NK1343 on target/bins/6f5941d5991a (before 602873161), ok with $NIKAIA_OLD test --both-settings --filter; no compiler change
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: scripts/probe.nika refuses a --file outside the working directory, so a scratchpad probe needs a plain nikaia run
Disk freed: none (cache 1.3G, 15G free)
Reviewed: aec205e0bfd07a6f017324b18d940debb766a1e3613758c3c1baaa3d9aa6e167
Pushed: local de774caa823e3b8872ab8910a2a059ee4b2d6c04
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
