Result: done
Files: tests/compiler/tests/async_group_in_a_trait_method_throws.nika tests/compiler/tests/async_group_in_a_trait_method_throws.stdout
Commit: test: a trait method's group whose parts throw builds at user-parallelism yes and its caller catches (pins the fix of #2819)
Body: The Found's probe (load throws Failed::Missing, both() holds `(async load(), async load())`, Disk.listed returns both(), main catches) prints `caught` with `nikaia run --user-parallelism yes` and `no` on develop cbbde47af; the NK1343 Send error was fixed by "async: pinned pool tasks and trait methods without + Send let a group live in a task at user-parallelism yes" (the fix for #2830; ADR-async-v7 D20: a pausing trait method head is `impl Future` without `+ Send`, user tasks start pinned). The existing async_group_in_a_trait_method test pins only the non-throwing path; the new test pins the throwing one.
Fixes: #2819
Pushed: local f5838ccad528985a882aa51f6031f594964159a2
Tests: new async_group_in_a_trait_method_throws green with --both-settings on $NIKAIA_OLD (cbbde47af); fails-before not shown: no binary from before the fixing commit exists in target/bins and a second target/ is not allowed; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none; target/nikaia-project-tests 2.0G, disk 12G free, no new cache entry over 100 MB
Reviewed: 5aaa9ae3fb289b72f5809518c5a36d31044797d43f4eec5769e13ca02e0bf07d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
