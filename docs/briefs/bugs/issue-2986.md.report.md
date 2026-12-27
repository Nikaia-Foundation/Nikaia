Result: done
Files: tests/compiler/tests/packages_yaml_reaches_its_book_fixpoint_in_one_build.nika tests/compiler/tests/packages_yaml_reaches_its_book_fixpoint_in_one_build.stdout
Commit: tests: packages/yaml reaches its proofs-book fixpoint in one build from no book (pins the fix for the field pre-walk's lost facts)
Body: The Found's probe passes on develop d5fb6def4 ($NIKAIA_OLD): a copy of packages/yaml with `: > nikaia.proofs; rm -rf target; nikaia build; rm -rf target; nikaia build --locked` gives build=0 (1224 book lines) and locked=0, as ADR-270 D19 asks (one build from no book is the fixpoint). Fixed, by reading the commits since the third run of #2971 (no bisect: no older binary is kept and a second target/ is not allowed), by "nikaia.proofs: a walk keeps every proved answer, a rejected guess's too" (the fix for #2991, whose reduced test a_rejected_guess_keeps_its_proved_answers is yaml's Emitter W with indents/indent/column) and "nikaia.proofs: a walk whose questions the book does not answer is searched, not adopted as one that kept nothing" (the book-alone fields/returns walk was adopted and lost the found field rules, the Found's suspected cause). The new test copies packages/yaml, empties its book, builds with --no-cache, then checks the book is written, --locked passes, and a rebuild keeps the same book.
Fixes: #2986
Pushed: local 56f03a4d464922005452be973a960f5389a9f10d
Tests: packages_yaml_reaches_its_book_fixpoint_in_one_build green with --both-settings on $NIKAIA_OLD (d5fb6def4), about 11 s; not run against an unfixed compiler (the fix landed 2026-11-30, no binary from before it is kept); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: scratch yaml copies removed; target/nikaia-project-tests 2.4G, disk 7.4G free, no new cache entry over 100 MB
Reviewed: f903a21e11daf9eb746a3190e6603d397ac460f9de93f225ede30e06963adbd0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
