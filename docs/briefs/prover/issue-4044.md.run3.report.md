Result: blocked
Files: none
Commit: none
Body: nothing built or committed. HEAD a62cc7f33 holds #4427's fix (030976a43) and #4428's (aee878077, item 2), so only items 1 and 3-5 are left. Item 1 is open as a design question (below), and items 3-5 depend on it: item 3 by ADR-prover-graph-v1 §5 and the supervisor's own comment after run 2, item 4 by its own text ("With the site answers read once (item 1)"), and item 5 measures item 1. The label went back to `ready` because #4427/#4428 were done, but that does not settle item 1.
Pushed: none
Tests: none run (nothing changed); target/fast/nikaia matches HEAD's crates/
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: how item 1's "the site answers of the worklist's settled state are kept per site" is built. The found walk (bounds_found: bounds_returns walks only free functions that return a whole number or a list, under assumed return candidates; bounds_fields walks only writer bodies) asks no site goal. proven_for_lowering's bp_walk_adopted -> bounds_aggressive (bounds_proven.nika 1305) is the only per-site walk. It walks every body through loops with the settled derived preconditions and rules, and the report and lowering already take its kept answer (proven_kept_or_walked, proven_taken), so no site is asked twice today except by the book-alone and searching pair inside bp_walk_adopted. Dropping it needs either (a) the worklist to walk every body in the site walk's setup and keep each body's last goals, where D4 forbids reading a goal asked while a candidate still stands, so a body whose reads changed after its last walk is walked again, or (b) D1's goals compiled with ports, which D1a (#4212) put aside and #4041's run 8 left as a design. Say which one, and whether "the second walk" means proven_for_lowering's whole walk (52 G) or the book-alone/searching pair inside bp_walk_adopted (47 G)
Changelog: none
Issue: wrong I7: item 1 says the worklist's settled state holds site answers, but bounds_returns/bounds_fields ask no site goal (bounds_walk.nika 17992); broke I5: item 1 sets no rule for which walk's goals count as settled under D4's candidates; broke I3: the issue went `ready` once #4427/#4428 were done, but the supervisor's comment after run 2 still has items 1 and 3-5 waiting for the D1/D5 build, which no issue holds
Owner: none
Comment: #4044 Run 3 blocked before any edit. Item 1 (and items 3-5 behind it) needs a decision: does the worklist walk every body in bp_walk_adopted's setup and re-walk a body whose reads changed after its last walk, or are goals compiled with ports (D1, put aside by D1a)? Also: does "the second walk" mean proven_for_lowering (52 G) or the book-alone/searching pair inside bp_walk_adopted (47 G)?
Friction: the issue was labelled `ready` while the supervisor's own comment after run 2 still has items 1 and 3-5 waiting for D1/D5, so this run spent its first turns finding that again
Disk freed: none; target/nikaia-project-tests 1.7G, / 11G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4542
