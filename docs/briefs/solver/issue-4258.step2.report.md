Result: done
Files: tools/alethe/.gitignore tools/alethe/nikaia.contracts tools/alethe/nikaia.derived tools/alethe/nikaia.lock tools/alethe/nikaia.proofs tools/alethe/nikaia.toml tools/alethe/src/main.nika tests/compiler/tests/the_alethe_tool_exports_a_books_certificates.nika tests/compiler/tests/the_alethe_tool_exports_a_books_certificates.stdout
Commit: tools/alethe: a book's R and S certificates written as Alethe beside its dumped questions, and checked by Carcara where it is installed
Part: #4258
Changelog: `nikaia run --project tools/alethe -- DUMPDIR BOOK` writes `<key>.alethe` beside each question `NIKAIA_DUMP_QUERIES` dumped whose entry in BOOK is proved by an `R` or `S` certificate, runs `carcara check` on each where Carcara is on PATH (`NIKAIA_CARCARA` names another program), prints `exported N, valid N, invalid N, not exported N (by form: ...)` and exits non-zero on an invalid proof.
Reviewed: 2ae8582dc30b7b9d065ee5ffd66dbba2a7eba0c11e79eb2adc8b7b027a72a2e8
Pushed: local 3703d0401cd2cb76fcd37ffaf1b4d5a694a529d3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
