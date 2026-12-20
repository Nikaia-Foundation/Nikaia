Result: done
Files: benches/perf.baseline benches/vcf/vcf.nika
Commit: perf.baseline: rows vcf.nikaia, vcf.rust and vcf.bcftools
Body: The performance gate writes the VCF input with `vcf.nika -- --input 100000`, builds the Rust control and bcftools 1.16 (`vcf.nika -- --bcftools {work}`, which now takes a relative work directory), builds nikaia-vcf as a `nikaia` line trusting stdin and args, and counts the three as runtime rows at 1 %, on callgrind-x86_64 only until the arm runner records them. Recorded by `perfgate.nika --bless` on a baseline of only these lines: vcf.nikaia 176,408,322, vcf.rust 197,085,186 (RATIO 0.90), vcf.bcftools 2,241,314,180.
Part: #4145
Changelog: none
Reviewed: 80f0c927157e3716e2e1733914346bcb0ba0130f84ee8dea9c12cfc71371fc7a
Pushed: local d2b52b1ccd7cf07d7e5707a9c7cde659da0a2cac
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
