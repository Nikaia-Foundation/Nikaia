Result: done
Files: crates/nikaia-std/src/compiler/proofs_answers.nika crates/nikaia-std/src/compiler/lowered/proofs_answers.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs
Commit: proofs: a question the book holds no entry for, asked again unsearched, is looked up by its held key, not normalised again (logic -1.5 % Ir)
Body: ProofsThread.unrecorded holds written text -> key (at most PROOFS_UNRECORDED = 65536, cleared when full) for each question proofs_ask_normal found no book entry for; proofs_ask_as, on a normals miss with search off, asks it through proofs_unrecorded (trail insert or book.asked, then the shared tail proofs_unsearched, split out of proofs_ask_normal unchanged) when the book still holds no entry for that key, else the full path. Keys are of the normal form, so normal forms stay apart. Callgrind, check src/main.nika on packages/logic (target/ removed), HEAD c0268e016 vs this change, output identical: 637,350,521,829 -> 627,743,938,163 Ir (-1.51 %); proofs_normal 205,757 -> 171,099 calls (58.4 G -> 48.7 G).
Fixes: #3096
Tests: tests/compiler --both-settings filters book 5, locked 4, walk 76, trace 7 passed; lower-std fixpoint clean; logic check output identical before/after; no new test: the change is cost only, no output or NK code to pin.
Gate: green
Deviation: shapes (A) shared term arena and (B) text table before proofs_known were not built: t.known already is a per-thread table by written text (B exists), and the profile puts the repeat cost in proofs_normal of book-less questions, which neither shape removes; built the narrower table that does.
Found: none
Needs: none
Changelog: check --bounds no longer normalises again a question the book holds no entry for when a walk asks it again unsearched; packages/logic check 1.5 % cheaper by callgrind, output and keys unchanged.
Issue: wrong I7: on c0268e016 proofs_known costs 0.44 G Ir (0.07 %), not the 2.6 % tail; the repeat cost is proofs_normal (205,757 calls for 252,645 misses, 9.16 %), mostly questions with no book entry that never enter t.known; after this fix 171,099 normalisations remain, most first asks on their thread: ProofsThread is thread_local (crates/nikaia/src/proofs.rs:105), so repeats on other workers stay, at most about 38k x 284k Ir (~1.7 %).
Comment: #3096 Fact: Ledger and bounds proofs | 2026-12-14 c0268e016: callgrind check src/main.nika packages/logic 637,350,521,829 Ir; proofs_ask_as 81.97 G (311,330 calls), proofs_normal 58.4 G (205,757), proofs_written 7.18 G, proofs_known 0.44 G; after this fix 627,743,938,163 Ir. Each run about 1 h under callgrind.
Friction: none
Disk freed: target/nikaia-project-tests 1.8G kept (5.3G free on /), no new cache entry over 100 MB; scratch logic target/ removed
Reviewed: 6b89ca972cd7545d0910901cd789cbd8483c99a188ca3a912fa7004b0f46dc5e
Pushed: local 9b450c7f5e4a772d17858f392d6e7f8d7fdf100d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-14: auto-accepted (Result/Deviation as written)
