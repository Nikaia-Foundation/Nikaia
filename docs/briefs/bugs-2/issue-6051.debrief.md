Fact: Core | `nikaia test --bless` records a `.stderr` or `.stops` only where that file already exists, so create it empty first (2026-12-28, 5fa0bc2b)
Fact: Core | `nikaia fmt` on `check_core_args.nika` or `check_core_method.nika` re-indents lines you did not write, so look at `git diff` after it and keep only your hunks (2026-12-28, 5fa0bc2b)
