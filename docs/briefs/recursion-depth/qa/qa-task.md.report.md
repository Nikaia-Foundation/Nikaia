Result: done
Files: docs/specification/10-nikaia-light.md docs/specification/adr/adr-generic-traits-v1.md
Commit: The generic trait example marks the item its impl keeps with keep
Body: 4f841f2cac refuses with NK1264 an impl that keeps a value its trait lends; the example `Shelf[T].put` in Part I (block 10-nikaia-light.md #71) pushes `item: T` into its list while `Store[T]` lent it. Trait and impl now write `keep item: T`, also in the ADR's copy of the example; both specification baselines hold again unchanged.
Pushed: local e420f9f28261be975119a69cdf14fb9ada6f3379
Tests: cargo test --test it -- specification:: 5 passed (2 of them red before); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: 3a75d35b28726cf3e2b8f37a362153dcd11bc3cac1718b424ea89f362e50f8c9
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
