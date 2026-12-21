1. **What cost the most:** a second build cycle, about 10 minutes. The first fix unviewed the parameter, but `door_view_handed_back` still marked the block's returned value for the `*b` copy, so Rust refused `*b` on a `bool`. I found the second site only from the lowered output, after a build.
2. **What I had to look up:** the contract key `SharedMut::access` in `std.contracts`; where `sort_by` records `copied_item_params` (`check_core_call_on_described`); `door_views_handed_back` and its `door_copies` fact (`check_core_args.nika`, #1454); and that `SharedMut(3)` is typed `SharedMut[?]`. The issue named the first two by name only.
3. **Checks run:**
   - Run: the probe on HEAD, the new test on `$NIKAIA_OLD` (fails-before), two build cycles, the door tests in both settings, the 12 other `.access` tests, a `Locked` field probe, fmt, clippy, pre-push, and the dry-run review.
   - Wasted: the first cycle (it missed the `door_copies` site), and the `char` probe in my script, which shell quoting broke.
4. **One change that would have saved the most:** builder.md's probe matrix could say "for a lambda-parameter fix, also probe the lambda handing the parameter back as its result". That shape is the one that showed the second site.
5. **What the issue lacked:**
   - `broke I7`: the suspected cause named only the contract and `check_core_method`, not the `door_copies` site in `check_core_args.nika` (#1454) that writes `*b` and must change with it.
   - `rules-gap`: it named no neighbour shapes (an open number, a typed number, a tuple); the open-number one fails for a separate cause.
6. **Traps:**
   - `Fact: Lowering and lower-std | A door's block over copying content goes through two facts, copied_item_params (the &a pattern) and door_copies (the *x on a handed-back parameter, check_core_args.nika door_view_handed_back), and a change to one must match the other.`
   - `Fact: Probes | SharedMut(3) with no type written is SharedMut[?] in the checker (its open number is not tracked), so write SharedMut[i64] in a door probe unless the open number is the point.`
7. `Fact: none`
