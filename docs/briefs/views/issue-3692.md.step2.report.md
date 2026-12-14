Result: partial
Files: guide/ownership.md guide/syntax.md
Commit: The guide says a `for` at a list's last use takes its elements, and keeps `drain()` for fields and `mut` parameters
Part: #3692
Changelog: The guide's ownership chapter walks `people` without `.drain()` where the loop is its last use, and its `NK1102` example reads `people` after the loop, with the help that marks that read.
Reviewed: ad5846e0b3942992f14d1dc227e8ddc761e7d209cebfe8bc19763d5051155c26
Pushed: local 5b71f56eb7bde20440fc5125c1ee37416d74e50c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Wc6qsxoFp3VVcFG
