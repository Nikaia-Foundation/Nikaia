Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_relower.nika tests/compiler/tests/drive_relower.stdout
Commit: A check's merge lowers with their compiler when it regenerates with their emitter
Body: merge-develop was red (NK1171, `BTreeSet.retain`) because a check's merge passes its own pre-merge binary as LOWER; the "their emitter" fallback built develop's compiler but still lowered with the old one. The first lowering of that fallback now runs the compiler just built in the tree target.
Pushed: local 2b6ac353d66361be9cf76882e76b857d20a53cd0
Tests: nikaia test --filter drive_ (51 passed); the new case of drive_relower failed against the unfixed drive.nika; pre-push
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The driver's check before a mark can merge a develop whose compiler sources use a new `std` method
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 8b82c8391d0990adfdefa4c7347a769a744633ca708fcac14782d82397d28e42
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
