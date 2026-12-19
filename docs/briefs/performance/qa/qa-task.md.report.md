Result: done
Files: tests/compiler/tests/a_small_copys_self_is_lowered_by_value.nika tests/compiler/tests/a_small_copys_self_is_lowered_by_value.stdout
Commit: The older small-copy self test expects by-value self for a method whose result is a String, as the twin of the same issue lowers it
Body: two builds of #3939 met: the pushed one kept &self where the result is no copy, the unpushed twin (A read-only self of a small copy is taken by value) takes self there too; its own test pins that shown(self); the older test now says the same.
Part: #3939
Pushed: local 06b65c0c2170fb2aa0a296e349102d72cad42727
Tests: tests/compiler a_small_copys_self_is_lowered_by_value passes with --both-settings (failed on HEAD)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: b12e9f5467069148295bd50222c82098cc10f8c661a6ea86b4c33d3b144f2179
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
