1. **Cost:** very little (about $0.22). The largest items were reading `qa-input.txt`, which overflowed twice at 40–55 KB, mostly because of its long list of unpushed commits, and running the two builds and tests.
2. **Look-ups:** spec block #71's source, the NK1264 row, and the #5477 commit and report. The input could have named the changed block (`#71 lowered → refused [NK1264]`), but the suite log cuts it off in a full-file assertion dump.
3. **Checks:** I regenerated the spec output, ran `specification::` (5 passed) and ran `pre-push.nika`; all were useful. One repeat regeneration plus `diff` was wasted, because `$S` did not survive into the next call.
4. **One change:** have the driver put the line diff of `EXPECTED.txt` or `COMPILES.txt` into `qa-input.txt` in place of the two whole strings.
5. **What the work order lacked:**
   - `rules-gap`: #5477's run changed which programs are refused but ran no `specification::` test, so the broken spec example only showed in the batch's short checks.
6. Fact: Core | A change that makes the checker refuse more also runs `cargo test --profile fast -p nikaia --test it -- specification::` before the commit (about 10 s once built), since `pre-push.nika`'s `expectations` step does not cover the specification's blocks (4f841f2cac, 2026-12-26).
7. Fact: none
