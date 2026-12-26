Result: partial
Pushed: local 7826b125
Tests: text_replace_in_place (new; same output on old binary, it checks behaviour stays while the lowering changes), a_replaced_text_is_its_own, regex_replace_all green --both-settings; task-block text:: 4 passed; clippy, fmt, pre-push green; lower-std fixpoint holds
Gate: green
Body: D4 in part: x = x.replace/replacen(a, b) on an owned text name -> search::replace_in(&mut x, &a, &b); a replace on a replace's result -> search::replaced(temp, ..); checker facts text_replaces, replaced_in_place, replaced_assigns. New Rust: task_block::text::{replace_in, replacen_in}, nikaia_std::search::{replace_in, replacen_in, replaced, replacedn}, TextNeedle::replaced_in_place
Deviation: none
Found: none
Needs: none
Owner: none
Changelog: Replacing text reuses its buffer: `x = x.replace(a, b)` and every `replace` after the first in a chain write into the existing text instead of allocating a new one (ADR-text-reuse-1 D4).
Issue: #1589 items left: step 3 (NK1343 crash on `let mut rest = line[m..]; rest += "!"`, which is in effect D2), D2 (a changed cut takes its source's buffer), D3, D5 ledger, D4's `let y = x.replace(..)` with x dead (needs liveness), a chain whose last link is `replacen` (`s.replace("a","b").replacen("b","cd",1)` still lowers to search::replacen, cause unknown), the measurement
Comment: #1589 Run 2 committed 7826b125: D4 in place for `x = x.replace(..)` and for replace chains; D2, D3, D5, step 3 and the measurement are still open.
Friction: the first --both-settings run of text_replace_in_place failed with a rustc refusal while `cargo fmt --all` was rewriting crates/unsafe/task-block/src/text.rs mid-build; it passed on two reruns, so the cause was probably the concurrent fmt
Disk freed: target/unsafe 220M deleted; target/nikaia-project-tests 1.7G; / 15G free; no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-19: auto-accepted (Result/Deviation as written)
