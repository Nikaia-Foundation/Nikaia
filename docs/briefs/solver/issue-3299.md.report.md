Result: done
Files: tests/compiler/tests/a_heap_pop_keeps_its_top_bound_past_many_length_equations.nika tests/compiler/tests/a_heap_pop_keeps_its_top_bound_past_many_length_equations.bounds tests/compiler/tests/a_heap_pop_keeps_its_top_bound_past_many_length_equations.stdout
Commit: bounds: pin heap pop's top bound past eight equal-length lists (fixed by 73e19c879)
Body: The Found's probe (eight l lists) gives self.place[…] proved on develop, and packages/logic sv_sat.nika 956 (was 951) self.place[top as i64] is proved under check --bounds; fixed by "Bounds: a fact held again takes one place, a fact of the goal's names is nearest, every batch is given the index rules" (73e19c879, Fixes #3259), which built exactly the Found's selection change (copies take one place, a fact of the goal's names at distance 0); it carried no tests/compiler test, so this one pins it (I13).
Fixes: #3299
Tests: new a_heap_pop_keeps_its_top_bound_past_many_length_equations green under --both-settings on $NIKAIA_OLD (HEAD cd8db2ce0); not run against a pre-73e19c879 compiler (no saved binary, a rebuild of it would re-prove std); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (cache 1.6G, 27G free)
Reviewed: 60becac6fe29619f2bffd5f34c295ddf7fa1c50419d80b150f5b4fd72ffd6018
Pushed: local 7fc03ccabc85536c6cfbf17afe2e69d06e24a2fd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
