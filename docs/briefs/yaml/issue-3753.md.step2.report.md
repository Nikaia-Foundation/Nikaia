Result: partial
Files: examples/access-log/nikaia.lock examples/c-library/nikaia.lock examples/calc/nikaia.lock examples/config/nikaia.lock examples/crate-ledger/nikaia.lock examples/escaping/nikaia.lock examples/foreign-runtime/serve/nikaia.lock examples/hello-http/nikaia.lock examples/inventory/nikaia.lock examples/json/nikaia.lock examples/n-body/nikaia.lock examples/report/nikaia.lock examples/sqlite/nikaia.lock examples/tally/nikaia.lock examples/trend/nikaia.lock packages/logic/rod/nikaia.lock tests/build-time/nikaia.lock tests/compiler/nikaia.lock tests/language/nikaia.lock tests/page-examples/nikaia.lock 
Commit: Committed nikaia.lock files: checked-text no longer depends on rayon
Body: Part of #3753. Follows the commit that gave checked-text its threads feature in place of rayon: each committed nikaia.lock that lists checked-text drops its rayon dependency line, as nikaia build writes it now (k-nucleotide's lock goes with its ledger in the record's commit).
Changelog: none
Reviewed: 89428ccbab18aac47a475022d4aa5c810cb012ccdd69cb88f141e1a811025f3a
Pushed: local ed1d85b509c2648a781304f9d3b34131ea0f1143
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
