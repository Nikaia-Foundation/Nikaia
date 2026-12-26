Result: done
Files: none
Commit: none
Body: nothing to build in this run, because the two items the first run left open were already fixed on develop. bounding_in_elements (pattern 2, text formatted only to be compared) is now done by the compiler: "A text formatted only to be compared is checked in place, not built" (Fixes #2405) lowers starts_with/ends_with/contains/== with an f-string of text parts to strip_prefix/find chains, and lowered/bounds_walk.rs:1765 has no format!. lg_contradictory_at is fixed by "mut on one name of a tuple pattern" (Fixes #1133): the ranks are written in place in one BTreeMap, with no BTreeSet. Record of the ten sites: proofs_ask and lg_indexed/lg_formula/lg_junction are done by the compiler (as_bytes, reserve; 46045b3ad); bounding_in_elements is done by the compiler (#2405); lg_contradictory_at is fixed in the source (#1133); lg_written was already sized; LgIndexed::items (extends per part, length unknown), lg_normal_of (texts kept as sort keys) and TermArena::var (the clone is the arena's stored copy) are not worth a warning. Pattern 1 (List/Text made anew each turn) has no site among the ten. Pattern 4 (a map keyed by Text cloned from a slice that outlives it, e.g. lg_contradictory_at's ranks) is not worth a warning, because a ref-keyed map is a views decision. No warning was added, so NK1380-NK1384 are unused and the compiler's source builds without these warnings.
Pushed: none
Tests: none run, because nothing changed; checked lowered/bounds_walk.rs bounding_in_elements (no format!) and logic_lia.nika lg_contradictory_at (no BTreeSet) by reading them
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #2385 Done when holds, with no commit from this run. Every site of the ten has a verdict. Done by the compiler: proofs_ask and the hash sites (as_bytes), lg_indexed/lg_formula/lg_junction (reserve), and bounding_in_elements (text formatted only to be compared, checked in place by the fix for #2405). Fixed in the source: lg_contradictory_at, whose ranks are written in place by the fix for #1133. Already sized: lg_written. Not worth a warning: LgIndexed::items (length unknown), lg_normal_of (texts kept as sort keys), TermArena::var (the clone is the stored copy) and pattern 4 (Text keys cloned from a longer-lived slice; a ref-keyed map is a views decision). Pattern 1 has no site among the ten. NK1380-NK1384 are unused and can be released. Please close this issue by hand: no commit carries Fixes #2385.
Friction: none
Disk freed: none (target/nikaia-project-tests 1.7G, / 8.5G free; no new cache entries)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-22: accepted, nothing to build; Hint for the allocation hints in source code that the compiler can't remove (#2385) is closed by hand
