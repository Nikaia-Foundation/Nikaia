Result: done
Files: tools/bench-history.nika .github/workflows/bench-history.yml tests/compiler/tests/bench_history_vcf.nika tests/compiler/tests/bench_history_vcf.stdout benches/vcf/vcf.nika
Commit: bench-history: the VCF suite, nikaia-vcf against bcftools stats and the Rust control
Body: The daily history counts `benches/vcf/vcf.nika -- --tsv` (suite `vcf`, case `stats`, variants `nikaia`, `rust`, `bcftools`); `page` draws a panel of the three and a table section with each program's counts and its ratios to the Rust control and to bcftools, nikaia-vcf's marked. bcftools is C, so no Rust program a Nikaia ratio divides by. vcf.nika reports a bcftools it could not build on stderr, so the rows stay clean.
Fixes: #4145
Changelog: The performance page gains the VCF suite: nikaia-vcf against bcftools stats and the same algorithm in Rust, day by day.
Reviewed: 11d72c015b04a6fbda79cdeef8fa1c1f47789a9338bead0f953413d6fe0f721e
Pushed: local 4cf2da5a934c0b21a54023a22e27031a35a1dc3e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
