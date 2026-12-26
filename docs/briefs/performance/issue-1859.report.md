Result: done
Files: crates/nikaia-std/src/io.rs crates/nikaia-std/src/fs.rs crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_arguments.nika crates/nikaia-std/src/compiler/check_exprs.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arguments.rs crates/nikaia-std/src/compiler/lowered/check_exprs.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs tests/compiler/tests/print_bytes_writes_them_unchanged.nika tests/compiler/tests/print_bytes_writes_them_unchanged.stdout tests/compiler/tests/print_bytes_writes_them_unchanged.stderr tests/compiler/tests/bytes_in_a_text_hole_is_refused.nika tests/compiler/tests/bytes_in_a_text_hole_is_refused.stderr
Commit: print and println of Bytes write them unchanged; Bytes in a text f"…" hole is NK1201
Body: The checker records a print call's Bytes argument (new fact printed_bytes, check_arguments.nika), and the emitter writes it as nikaia_std::io::print_bytes(&(b), to_err, newline) (emit_core_args.nika emit_call_print), through the same locked stdout/stderr as text. Bytes in a text f"…" hole, inside a print call too, is now NK1201 "You can't put `Bytes` in an `f"…"` hole" (check_exprs.nika a_value_with_no_text_in_a_hole), not NK1343. Rust added to the std runtime: io::print_bytes plus bytes_written (about 20 lines); fs::path::print now calls it, which drops its own write code and the copy it made of the bytes.
Fixes: #1859
Tests: new print_bytes_writes_them_unchanged (raw \310\n and \377 on stdout, checked with od on a direct run as well) and bytes_in_a_text_hole_is_refused (.stderr): both green --both-settings; both failed with NK1343 on the old binary; bytes_text_lossy, fs_parts, fs_canonical, either_text_into_path, lent_path_option_param green; cargo test nikaia-std --lib io:: (8) and fs:: (16) green; lower-std fixpoint clean (rebuild after the second lower-std was a no-op); clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: print, println, eprint and eprintln take Bytes and write them unchanged (ADR-019 D7); Bytes in a hole of a text f"…" is refused with NK1201, not an internal error.
Issue: rules-gap: the issue did not say that nikaia test reads a program's stderr lossily, so a .stderr test cannot show non-UTF-8 bytes there (the test keeps stderr ASCII and checks raw bytes on stdout)
Owner: none
Comment: #1616 Unblocked: print(b) of Bytes now writes the bytes unchanged (#1859), so mandelbrot can write its PBM image.
Friction: none
Disk freed: none (tests cache 843M, disk 18G free, no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Pushed: local 82f5e63ca1a2a4bd54d8936edb5eb8d306015f72
