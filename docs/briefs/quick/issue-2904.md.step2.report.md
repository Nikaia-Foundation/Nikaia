Result: done
Files: benches/perf.baseline
Commit: perf.baseline: re-record the callgrind counts after the double count's fix; nothing got faster
Body: Every `row` count was recorded by perfgate summing callgrind's `summary:` and `totals:` lines, twice the real count (fixed in "perfgate: sum one totals line per callgrind file"). Re-recorded with `PERFGATE_METHOD=callgrind nikaia run scripts/perfgate.nika -- --bless` at f17fee56: every one of the 18 rows is lower, none raised, every digest unchanged; the `perf-aarch64` count lines (perf stat, never doubled) are untouched. Most rows fall by about half from the fix alone; this does not mean anything got faster. The rows that fall by other amounts: check.gate -24 % (recorded by hand from a single callgrind run in 5cc2e204a, so it was not doubled), check.drive -34 %, check.chain -45 %, brc.nikaia -65 %, fannkuch-redux.nikaia -90 %, vcf.nikaia -66 %, kernels.nikaia -54 %: the halving plus the compiler's gains since each row was last recorded.
Part: #2904
Reviewed: f94ff95157a8f7c52a36970248105959970f63645802545041f0e284ef9ebc9e
Pushed: local b0b92e590b8270d206ec3beb600559edb54a026f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
