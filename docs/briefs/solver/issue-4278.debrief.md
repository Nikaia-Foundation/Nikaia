1. **What cost the most:** two rounds of `nikaia check` on `scripts/drive.nika`. I wrote Rust habits that Nikaia refuses:
   - a `_ =>` catch-all arm (Nikaia wants `else =>`);
   - `rsplit("/").next() ?? p.clone()`, refused as NK1185, a view on one side of `??` and an owned `String` on the other;
   - `Some(a)` as a pattern (NK1117).
   Each took a re-check. Everything else went quickly.
2. **What I looked up:** the call sites of `drive_short_kind`, `drive_pin_tests`, `drive_handover` and `drive_watch_tests`, and whether a top-level `std/` exists (it doesn't). I also checked where the lane package's lowered output would be (there is none). The issue gave the function names, which helped. It could also have named `tests/compiler/tests/drive_pin.nika` as the test to extend.
3. **Checks:** `nikaia check` on the script, `drive_pin` once red and once blessed, a fails-before run of HEAD's `drive.nika` through `--pin-choice`, and `pre-push`. None were wasted. I built no compiler, since only a script changed.
4. **One change that would save the most:** a builder-facts line listing Nikaia's spellings for common Rust idioms: `else =>`, how to read an `Option` (`?? default`, never `Some(x)`), and `??` needing both sides the same kind (both views or both owned).
5. **What the issue lacked:**
   - `wrong I?` (I did not check which rule): item 1 names `std/`, which this repository does not have; std lives under `crates/`. My report filed this as `broke I5` without checking `docs/issues.md`; the number is a guess and the commit script flagged it.
   - `rules-gap`: the issue says "the lane package's own lowered output, if any" without saying whether any exists. None does for `packages/logic`.
   - `knowledge: Scripts | --handover cannot be tested by a test program because it builds the compiler in the tree worktree; only --pin-choice and --pin-tests have test hooks.`
6. Fact: Core | In Nikaia a whole-match catch-all arm is `else =>`; `_` is refused there, and an `Option` is read with `?? default`, since a bare `Some(x)` pattern is NK1117.
   Fact: Core | `a ?? b` needs both sides the same kind: a view on the left and an owned `String` on the right is NK1185, so compare with `ends_with` or use a literal as the fallback.
7. Fact: Scripts | The pin logic lives in `scripts/drive.nika`: `drive_pin_scope`, `drive_short_kind`, `drive_pin_tests` and `drive_handover`, with the help line near 2337. Its test is `tests/compiler/tests/drive_pin.nika`, which drives `--pin-choice` and `--pin-tests` against a stub pinned compiler (2026-12-20, 660e88ea).
