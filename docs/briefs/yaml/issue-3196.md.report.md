Result: done
Files: packages/yaml/src/main.nika packages/yaml/nikaia.contracts packages/yaml/nikaia.derived packages/yaml/nikaia.lock packages/yaml/tests/bounds.stdout benches/yaml/README.md
Commit: yaml: a plain scalar is resolved by the core schema in documents' tag walk, not while it is parsed, so the events resolve none
Body: `Plain` keeps a scalar with no core tag (or another tag) as a `Value::Str` and `tags_fit`, the walk `documents` already makes, resolves it once (`settled`); `resolve(k, s, plain)` became `tag_fixed(k, s)`, the kind a core tag fixes. Readers of the resolved kind: `documents`, hence `read`, `parse`, `load` and `events(docs)`; `Yaml::events` reads none and now gives every plain scalar without a kind-fixing core tag its `text` (`1`, `true` too; event lines unchanged). Callgrind, checks off, opt 3 + LTO, outputs byte-identical on small, large, deep, scalars: events large 2,314.3 to 2,225.7 M (deep 62.83 to 61.92, scalars 93.24 to 93.17, small 0.629 to 0.625), no plain_kind/is_int left; load large 3,874.0 to 3,862.0 M (deep 87.29 to 87.24, scalars 96.008 to 96.008, small 0.749 to 0.748), is_int reached 883,422 times before and after (920,048 Plain parses). Needed the compiler fix of the commit before (a mut parameter whose own views go back into it). bounds.stdout: line numbers only.
Fixes: #3196
Pushed: local 16688fe2b84086f14fc927b8398392d9a11a7184
Tests: tests/compiler mut_parameter_stores_its_own_view (new; NK1343 on the binary before the fix, passes after, both settings), filters mut_parameter (33) and place (44) both settings green; packages/yaml `nikaia test` 38/38 (bounds re-recorded, line numbers only; yaml_test_suite green); pre-push green incl. expectations (791); bench outputs byte-identical on 4 inputs; cargo clippy not run (only lowered Rust changed).
Gate: green
Deviation: item 3's figures are in a README paragraph, not a regenerated table (bench.nika's Rust rows not recounted)
Found: none
Needs: none
Changelog: yaml: `Yaml::events` no longer resolves plain scalars by the core schema (events large 3.8 % fewer instructions); a `mut` parameter may assign its own view fields into one another (was NK1343).
Issue: complete
Friction: none
Disk freed: scratch builds and callgrind files (about 1 GB); project-tests cache see final note
Reviewed: 1cae6108b7a21480e81a7cf29de2c44c70e0b96a2fe0caa8065447b4813382ef
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
