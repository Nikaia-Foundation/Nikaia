Result: done
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_range_of_open_numbers_filters_by_its_item.nika tests/compiler/tests/a_range_of_open_numbers_filters_by_its_item.stdout
Commit: A range of open numbers gives its filter lambda a copied item pattern
Part: #2103
Changelog: Fixed: `(1..3).filter(fn(x) { x > 1 })` builds; a range literal's item copies, so its filter lambda takes `|&x|` (rustc refused it with mismatched types).
Reviewed: e4bb4023361fea0ecf0993bb60f1cd7288e7cd252204c8e547b6c86f8fc87090
Pushed: local 6374a25121bbd772d526acc526a5fcf3c5a181fa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
