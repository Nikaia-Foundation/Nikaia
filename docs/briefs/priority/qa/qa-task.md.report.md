Result: done
Files: crates/nikaia/tests/it/project.rs
Commit: The std-is-built-once test builds into a cache of its own
Body: project::a_second_project_links_the_std_the_first_one_built watched the compiled std in the shared test cache, which is pruned to NIKAIA_CACHE_LIMIT (2G in the driver's run); tests running beside it evicted the entry between its two builds (`now.get(path)` was None). It now uses a scratch cache, with the same assertions.
Pushed: local d9d1f9d815e17884db20049ecf7ec88a913c18eb
Tests: project::a_second_project (1 passed, 58 s); clippy; pre-push
Gate: green
Deviation: the eviction race was not reproduced on demand; it is read from the failure (`left: None`), the cache size (3.1G, one rlib entry 1.9G) and the 2G limit.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 3d9e1499b5440d15c8d492897f98cd092682c812ecb7e8534c33ad3dac57d0d4
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
