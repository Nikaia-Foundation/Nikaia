1. **Cost:** three `lower-std` and build cycles (8 to 11 minutes each, plus one 4-minute `lower-std`). Two were for false refusals in my own drafts (`text_lines.nika`, a small struct read by `get`). An unfinished `tests/compiler` run took about 20 minutes, the final gate 18.
2. **Looked up:** how `receiver_views` gets from the checker to the walk, what `lends_in` answers for library methods, and which results the emitter ties to `'a` instead of `&self`.
3. **Checks:** probe matrix on the old and new binary, `test --known`, filters `a_view_`, `change`, `views`, fmt, clippy, pre-push (expectations 1097), fixpoint. Wasted: the whole `tests/compiler` run, stopped without results, and two unit-test filters that matched 0 tests. My first probe matrix had the defect in its shared header and was run again.
4. **One change:** builder.md should say that a new refusal needs a matrix of correct programs (held views, copied elements, own iterators) run on the old binary before the first edit. I wrote mine before the first build, but without own iterators.
5. **Issue lacked:**
   - `wrong I7`: `vc_calls_of` binds the argument ahead rightly; the gap was in `vc_receiver_lent`, and the suggested check would show nothing for a method.
   - `rules-gap`: no rule asks an issue about a missing refusal to name the neighbouring programs that must stay accepted.
   - `knowledge: Probes | A view read out of a field, an element or a `get` that holds a view is copied, so changing its container beside it is correct.`
6. **Traps:**
   - Fact: Probes | Text from a literal is lowered `&'static str` and hides a borrow defect; build it with a function that calls `push_str`.
   - Fact: Lowering and lower-std | A new checker refusal is also run on std and the compiler by the new binary's `lower-std`, so a false refusal may show only after the build.
   - Fact: Core | The filters `units::view`, `units::check` (`it`) and `view_changes check_` (`nikaia-compiler --lib`) match 0 tests (2026-12-24, 83d3da43).
7. **Same area next:**
   - Fact: View changes (NK2305) | Key files: `view_changes.nika` (`vc_view_of`, `vc_handed_view`, `vc_receiver_lent`), marks set in `check_core_method.nika` and `check_core_call.nika` (`receiver_views`, `view_holders`).
   - Fact: View changes (NK2305) | A view marked `unsure` is not refused when the call makes it, but one bound by a plain `let` still is, which leaves the false refusal of `let c = l.step()`.
   - Fact: View changes (NK2305) | Measure with `nikaia test --filter` `a_view_` (107 tests), `change` (115) and `views` (151), about 7 minutes with a check of scripts and packages (2026-12-24, 83d3da43).
