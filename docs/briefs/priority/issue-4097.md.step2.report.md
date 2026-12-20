Result: partial
Files: crates/nikaia-compiler/src/check_types.nika crates/nikaia-compiler/src/lowered/check_types.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_std_ref_bytes_takes_a_vec_an_array_or_a_cut.nika tests/compiler/tests/a_std_ref_bytes_takes_a_vec_an_array_or_a_cut.stdout
Commit: compiler: a std signature's ref Bytes takes a list, an array or a cut of bytes, as a lent Bytes does
Part: #4097
Changelog: A `std` call whose parameter is a lent `Bytes` (`Bytes::starts_with`, `ends_with`, `eq_ignore_ascii_case`, `net::IpAddr::parse`) takes a `Vec[u8]`, an `Array[u8, N]` or a cut of either, as a program's own `b: Bytes` does (Part I 2.6, ADR-views-v5 D15).
Tests: a_std_ref_bytes_takes_a_vec_an_array_or_a_cut passes both settings, failed on the old binary (NK1102 x5); a_lent_bytes_takes_a_vec_an_array_or_a_cut and a_kept_bytes_is_handed_a_vec_with_bytes_of_it pass; lower-std fixpoint holds
Gate: green
Reviewed: 42551cd9a3f891019cfedc954bdd0d5f222ccba9bc3b00d07f9cb93caee66b0a
Pushed: local 856392be2c697a05a8c626f5c31a1ed4d7a2fc33
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
