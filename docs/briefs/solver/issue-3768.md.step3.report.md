Result: partial
Files: benches/sum-chain.nika benches/perf.baseline
Commit: The perf gate counts check --bounds on a chain of 256 additions to one variable
Body: `benches/sum-chain.nika` is #3768's probe at N=256, and `check.chain` its row in `benches/perf.baseline`, not recorded yet (count 0, digest -): the supervisor's first `--bless` records it. Measured on this tree with the fast profile: 529.3 M instructions (HEAD before #3768's commits: 1270.5 M at e2a207d87, issue figure).
Part: #3768
Changelog: none
Reviewed: cc3fe3973a6ee346c14a38cebb7950024dd409bae091c69fb8c8e4eb5d373a63
Pushed: local b5c1de93d388fe39e4211520a33d59bf55a2fc9c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
