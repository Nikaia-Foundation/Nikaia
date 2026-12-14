Result: done
Files: docs/phased-lowering-ledger-reads.md
Commit: docs: inventory of the ledger columns the check's walk reads, sorted for lowering in phases
Body: Every ledger read of check::walked and its callees, kind A, A-blocking or C; only the catch binding's thrown set and is_sync in Ty::Fn/Ty::Seq block phase A.
Fixes: #3479
Pushed: local 91454eca14344883d5b92a20570f68bcc21baa0a
Tests: doc only; pre-push green (index, fmt, adr-refs)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: meets I1-I13; Done when (comment on #761) is a Comment: line here
Owner: none
Comment: #761 Inventory of the check walk's ledger reads in docs/phased-lowering-ledger-reads.md (#3479). Library columns are final before the own package is checked, so only typing reads of own inferred columns block phase A. Two families do: (1) the thrown set that types the catch binding `error` (the_one_error, several_arrive, Ty::Seq.fails), built from own fails_with, code_throws, panics and places, about 12 sites in 8 files; way out: phase A records guarded callees, B closes throws over the call graph, then a re-walk of handler bodies only (A'), a small fixpoint when a handler changes a thrown set; (2) is_sync in Ty::Fn/Ty::Seq, read only by C; way out: carry "sync of callee K" and resolve in C, 2 sites. Every other read (keeps, lends, touches, locks, at_once, requires, mutates, borrows, derives, Newly) is C. Recommendation: go on; the added work is the handler re-walk, the rest is moving the rules into C as planned.
Friction: none
Disk freed: none (cache 2.8G, disk 9.6G free)
Reviewed: 7b84771c8dd7c2ef3fd079369c599fec7d2985a673a9b30cafff89657dfd30ed
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
