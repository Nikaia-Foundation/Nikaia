Result: done
Files: benches/vcf/README.md benches/vcf/control.rs benches/vcf/vcf.nika benches/vcf/nikaia-vcf/src/main.nika benches/vcf/nikaia-vcf/nikaia.toml benches/vcf/nikaia-vcf/LICENSE tests/compiler/tests/bench_vcf_tsv.nika tests/compiler/tests/bench_vcf_tsv.stdout tests/compiler/tests/fmt_holds_over_std_the_examples_and_the_packages.nika
Commit: benches/vcf: nikaia-vcf against bcftools stats and a Rust control, counted with callgrind
Body: Vendors nikaia-vcf (Silicon Scaffolding, Apache 2.0) at 6ae1b20 unchanged, adds control.rs (the same algorithm in plain Rust) and the driver vcf.nika: a fixed-seed GIAB-like VCF, nikaia-vcf built at opt-level 3 with one codegen unit and blocking I/O, bcftools 1.16 cloned and built where it can be, the nine counts compared byte for byte, each program counted with callgrind, a table or --tsv rows. The formatter's guard leaves the vendored program in its authors' shape. On 100,000 records (7d567713f): nikaia-vcf 882 instructions a record, the Rust control 985, bcftools 11,203.
Part: #4145
Changelog: benches/vcf: a VCF benchmark, nikaia-vcf against bcftools stats 1.16 and the same algorithm in Rust, counted with callgrind (`nikaia run benches/vcf/vcf.nika`).
Reviewed: f4276193186824bad976906de75a62e1010c9c03ef0c6002e582b61b2dd1ed99
Pushed: local 6d5336852bc09121521d8cb556c545daa82c1781
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
