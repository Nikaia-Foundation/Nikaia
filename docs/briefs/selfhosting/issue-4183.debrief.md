1. Almost nothing cost turns. The brief and the prompt's issue states showed #4182 open, so I wrote the blocked report in three tool calls. The only fix along the way was taking out a `Fixes: none` line I had first written into the report, which builder.md forbids.
2. I looked nothing up. The prompt held the dependency's state, and the issue comments said outright that it waits for #4182.
3. I ran no checks: no probe, no build, no tests. Nothing was wasted, because the dependency check ended the run before any of them.
4. The change that would save the most is in the driver, not the brief: don't write a brief for an issue whose `Built on #N` or `waits for #N` points at an issue still open. The driver's own comments say this twice. A whole agent start was spent only to say "blocked".
5. `complete`. The issue names its dependency in its first lines ("Built on Nikaia in crates/nikaia (#4182)"), and its status label should have kept it from being queued. One gap for the driver: "Built on #N" is not among the dependency words builder.md lists (`Needs`, `After`, `Blocked by`, `waits for`, `Depends on`). That makes it `rules-gap: "Built on #N" is not a dependency keyword for the driver or the builder`.
6. Fact: Core | "Built on #N" in an issue's first lines is a dependency like `Needs #N`: check that #N is closed before the first edit.
7. Fact: none
