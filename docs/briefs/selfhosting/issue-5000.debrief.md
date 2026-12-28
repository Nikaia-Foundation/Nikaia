Fact: Core | `nikaia fmt` rewrites a file indented with spaces to tabs throughout, so on such a file it buries the change in the diff (seen on line_breaks.nika, 2026-12-28, 0f5261ce8c)
Fact: Core | `nikaia grammars` takes files, not a directory ("Is a directory (os error 21)"), and tests/compiler/tests/known holds a known defect that it reports as a difference (2026-12-28, 88c25098)
