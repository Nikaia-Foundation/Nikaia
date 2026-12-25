Result: done
Files: crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered/views.rs tests/compiler/tests/a_view_of_a_bytes_parameter_is_kept_in_a_parameters_place.nika tests/compiler/tests/a_view_of_a_bytes_parameter_is_kept_in_a_parameters_place.stdout
Commit: A view of a `Bytes` parameter is kept in another parameter's place
Body: Two causes. `through_a_view` (keeps.nika) left only a `String` parameter lent when a call's view of it is stored, so a `Bytes` was taken by value and died with the call. `places_of` (views.nika) never took a plain `Bytes` as a source, so `n.push(b.text())` gave the signature no shared lifetime. An owned `Bytes` slot (`out: Vec[Bytes]`, a map's value, `out[0] = ..`) stores no view, so a cut kept there is still a count on the owner and the file stays mapped (ADR-373 D4, #2214). A second commit (issue-5129.step2.report.md) does the same for a method's argument kept in its subject.
Fixes: #5129
Pushed: local 32026a9e8e8bd6e627a69dc25009b7987f9b5dda
Tests: new a_view_of_a_bytes_parameter_is_kept_in_a_parameters_place green at both settings, FAILED on the unfixed compiler; tests/compiler filters bytes, tether, parameters_place, use_gzip, c_library, kept, view, place, stored, mapped all green (both settings); `it` modules keeps, result_source, stored_views, lending, views_kept, tethers, tether_keep, views_handed_back, contracts, bytes green; lower-std fixpoint; clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: **A `Bytes` parameter, or a cut of it, put in a struct literal that is pushed into another parameter's list is refused NK1343.** Probe, the whole file: `struct Kept {\n\tdata: Bytes,\n}\nfn remember(b: Bytes, mut k: Vec[Kept]) {\n\tk.push(Kept { data: b[0..<1] })\n}\nfn main() throws {\n\tlet mut k: Vec[Kept] = []\n\tremember(Bytes([97, 98]), k)\n\tprintln(k[0].data.len())\n}`. `nikaia run B.nika` gives `error[NK1343]: Internal compiler error. --> B.nika:5:2 ... Rustc output: `b` does not live long enough.`; it should print `1` (ADR-tether-v1 D27; NK1343's own help calls it a bug in Nikaia). `Kept { data: b }` fails too; the `String` twin (`data: String`, `Kept { data: b.trim() }`) works. Seen in the lowered text: `fn remember<'a>(b: Bytes, k: &mut Vec<Kept<'a>>)`, so the field is a view while `b` is taken by value. Cause suspected: keeps.nika, `keeps_lent_into_views` / `kept_cut_of_bytes` count `b` as kept (check: whether the contract of `remember` says `keeps = ["b"]`)
Needs: none
Changelog: **A view of a `Bytes` parameter can be kept in another parameter's place.** `n.push(name_of(b))` and `n.push(b.text() catch { "none" })` with `b: Bytes` and `mut n: Vec[String]` compile: `b` is lent for as long as `n` keeps the view, as a `String` already was (ADR-tether-v1 D27).
Issue: complete
Friction: `nikaia fmt` on views.nika rewrites about 30 unrelated blocks (its indentation of a multi-line condition changed since the file was last formatted), so own hunks had to be put back by hand
Disk freed: none; target/nikaia-project-tests 3.3G, 35G free on /; no new cache entry over 100 MB
Reviewed: d667cea958a44fb0678f571ec4d174cc383d8e2e96cc816746062a91cbb86cd0
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
