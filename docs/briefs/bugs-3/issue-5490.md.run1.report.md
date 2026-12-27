Result: blocked
Pushed: none
Tests: probes only, on the binary of HEAD (9646aaccd6); no test added, nothing built
Gate: green
Deviation: none
Found: none
Needs: #5467 on this lane's HEAD. The mark this issue extends (`dropped_views`, `mark_dropped_views` in text_tiers.nika, read in `expect_kept` of check_expect.nika) is in 133c2d014a "Beside a real view only the view of a temporary is refused", which is on queue/registry and in the package queue/26.12-17h, but not on develop or on HEAD. Building here would write the same mechanism a second time and conflict with it.
Changelog: none
Issue: broke I7: the suspected cause describes registry's tree and names no dependency; on develop `tier_struct_field` marks nothing, and the same struct handed back is NK1343 too, so the issue needed a `Needs #5467` line
Comment: #5490 Waits for #5467 (133c2d014a, on queue/registry, not on develop). The probe reproduces on 9646aaccd6. With `struct Made { name: String }`, `struct Pair { m: Made, k: i64 }`, `enum E { One(String), Two }`, `fn text(n: i64) -> String { return f"a b{n}" }`, `fn a(s: String) -> Made { return Made { name: s.trim() } }` and `fn e(s: String) -> E { return E::One(s.trim()) }` in the file, both called in `main`, these stop as NK1343 as well: `v.push(Made { name: text(3).trim() })`; `let v = [Made { name: text(3).trim() }]`; `m = Made { name: text(3).trim() }`; `let p = Pair { m: Made { name: text(3).trim() }, k: 1 }`; `let p = E::One(text(3).trim())`; `for l in text(3).split(" ") { v.push(Made { name: l }) }` with `v` declared outside the loop; a `let` of a struct whose field is `text(3).replace("a", "c").trim()`, `text(3).strip_prefix("a") ?? "n"` or `if text(1) == "a b1" { text(3).trim() } else { "z" }`; a struct as an `if` arm bound by a `let`. So marking only a `let` is too narrow, and a variant's part needs the mark too (it does not go through `tier_struct_field`). These run correctly today and a fix that marks every struct literal would newly refuse them: `show(Made { name: text(3).trim() })` with `fn show(m: Made)`, `println(Made { name: text(3).trim() }.name)`, `for l in text(3).split(" ") { let m = Made { name: l } ... }`, `let t = text(3)` then `Made { name: t.trim() }`, and `let name = text(3).trim()` then `Made { name }`. The `show(...)` line is already NK1106 when `a` is not in the file. `m0 with { name: text(3).trim() }` is NK1106 already.
Friction: none
Disk freed: none (target/nikaia-project-tests 2.3G, 15G free, no large cache entries checked or made for a test run)
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
Needs: #5467
