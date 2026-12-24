Result: done
Files: packages/gzip/src/main.nika packages/gzip/nikaia.lock packages/gzip/nikaia.derived tests/compiler/tests/a_build_time_loop_over_a_range_indexes_by_a_computed_place.nika
Commit: Mark the inclusive range heads of gzip and the build-time loop test as meant
Body: range_spelling asks every `for` head with a bare `..` to end in `// the end included`; the three heads that the gzip package and its compiler fix added are inclusive on purpose. gzip ledgers regenerated for the new source hash.
Pushed: local 123bc6774b7abfe6e069c1a81c7f29f20244871f
Tests: it range_spelling:: 6 passed; tests/compiler a_build_time_loop_over_a_range (both settings) ok; packages/gzip 2 passed; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: a72076365caa6b170ae48919b3855e1e679103a4582ad3dba6884640379afaa3
Disk freed: none (cache 3.3G, 38G free)
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
