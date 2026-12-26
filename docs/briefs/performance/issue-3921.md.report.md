Result: done
Files: benches/game/n-body/speed.nika
Commit: n-body speed.nika takes the shuffle_with reduction back with its scratch local: 163 instructions a step at x86-64-v3, 313 on aarch64 against 324
Body: Step 1 (the revert) was already on develop. The gain is back and is not worse on any platform. The scratch arrays (each pair's distance and its factor) are now locals of `advance`, not fields of System, so LLVM keeps them in registers; the 12-slot shuffle_with reduction of 56c93ce48 is kept. Measured on the step loop's instructions in the asm (opt-level 3, one codegen unit), rustc 1.100.1, which is CI's stable: aarch64 base 324 / 56c93ce48 332 / this change 313; x86-64 433 / 509 / 434; x86-64-v3 201 / 163 / 163. The aarch64 figures match CI: perf-aarch64's 65,089,974 / 200000 steps = 325.4 a step, and the red run's +7.9 a step against the asm's +8. The aarch64 cross-build was asm only (aarch64 rust-std plus clang for ring's C, no linker). Callgrind with local rustc 1.97, nikaia build --cpu: x86-64 510 -> 505, x86-64-v3 199 -> 165 a step. The output is the same at 50,000,000 steps on both CPU levels (md5 32c32132...). Forms that did not work: 12 slots without shuffles (aarch64 332); `[0,2,4,6]`/`[1,3,5,7]` deinterleave shuffles (no faddp, same as locs, v3 164); locals without shuffles (v3 181).
Fixes: #3921
Pushed: local c7ff50b1d74b7a92c7cf88284772eb568700b46e
Tests: pre-push green (fmt, adr-refs, badges, version). `nikaia fmt` clean. The output is identical to the reverted program at 1000 and 50,000,000 steps. No test program names speed.nika's code (simd_float_shuffle.nika only cites #3881 in a comment).
Gate: green
Deviation: the aarch64 count is the static instruction count of the step loop in cross-compiled asm (rustc 1.100.1, no aarch64 host or qemu here), not a perf run; its base figure matches CI's to 1 instruction a step
Found: none
Needs: none
Changelog: n-body speed.nika gets the shuffle_with reduction of #3881 back without the arm64 loss (#3921): the step's scratch is local, 163 instructions a step at x86-64-v3 (Rust #9 196.4), 313 on aarch64 against 324 before
Issue: complete
Comment: #3881 the shuffle_with reduction is back under #3921 with the step's scratch held in locals: aarch64 313 instructions a step against 324 before and 332 with the field form (rustc 1.100.1 asm), x86-64-v3 163
Friction: the local stable rustc is 1.97 and CI's is 1.100.1. At 1.97 the aarch64 loop counts 368 against CI's 325, and the shuffle form's loss shows as +13, not CI's +8. Only a separately installed `1.100.1` toolchain reproduced CI. Cargo 1.100 also writes `--emit asm` output to `release/build/<crate>/<hash>/out/`, not `deps/`.
Disk freed: 3.1G of scratch build dirs plus the 1.100.1 toolchain and the aarch64 rust-std removed; target/nikaia-project-tests 1.7G, / 28G free (60 %), no new cache entry over 100 MB
Reviewed: 52a3a7bac68b1d4680b4b3c59ede955bdc1ee48007ce7275038d3f71fb1c8492
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
