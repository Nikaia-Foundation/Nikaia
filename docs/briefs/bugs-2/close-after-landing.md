Close with a comment once the lane's commits are on develop (nothing to build):
* #5015: probably fixed by cd75cab444 of lane `library` (its message, 2026-12-24); once that is on develop, run the probe of the issue and close it, or set it back to `ready`.
* #5079: item 3 is built by lane library (ba4baf0956); it is last in batch.txt so that commit lands first. Where drive_resume conflicts with our d53989e178 (#5320 = #5235), keep one of the two.
