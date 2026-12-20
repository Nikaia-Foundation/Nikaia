Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_name_in_text.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_name_in_text.rs tests/compiler/tests/a_path_hole_in_text_asked_by_its_use_is_refused.nika tests/compiler/tests/a_path_hole_in_text_asked_by_its_use_is_refused.stderr
Commit: An f"…" with a file's name in a hole is text where its use asks for text, as a list item or a let's first use (ADR-319 D4)
Body: Probe on HEAD c730a5e1d: `many([f"{dir}/p.txt"])`, `let arg = f"{dir}/q.txt"` then `many([arg])` or `take(arg)`, and `let all: Vec[String] = [f"{dir}/s.txt"]` (dir = fs::scratch().path()) gave NK1102/NK1103 `Vec[fs::Path]`/`fs::Path`. By Part I 2.5 and ADR-319 D4 the use decides: where it asks for text the f"…" is a String and a path in a hole is refused with NK1201 at the hole (help: `.to_text()` or `.display()`), and a let without a type takes its type from its first use. Cause traced: check_core_expr_interpolated types an f"…" with any path hole `fs::Path`, and `a_name_in_text` (check_name_in_text.nika) only answered an f"…" written directly at the use. Fix: `a_name_in_text` also answers a list literal (each item against the element of a wanted Vec/Array/run) and a name bound by a `let` of such an f"…" (new `flow.path_lets`, filled in check_core_stmt beside `text_paths`). All four shapes now give NK1201.
Fixes: #2328
Pushed: local deca3ad105a95d413e6c91ff8ecd3c3b3fd9d1dd
Tests: new tests/compiler a_path_hole_in_text_asked_by_its_use_is_refused failed on the before binary (4 NK1102/NK1103) and is green --both-settings; bytes_in_a_text_hole_is_refused, fs_a_name_that_is_not_text_keeps_its_bytes, either_text_into_path, if_text_arms_to_fs_write, a_text_literal_into_an_owned_path_parameter_is_a_path, fs_parts, fs_path_same, lent_path_option_param, fstring_no_hole_braces, format_hole_before_changing_method, fs_a_name_is_checked_against_its_root green --both-settings; it file_paths:: literals:: 70 passed; lower-std fixpoint; clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An `f"…"` with a file's name in a hole, used as text as a list item or through a `let`, is refused at the hole with NK1201 (write `.to_text()` or `.display()`), not with a `Vec[fs::Path]` mismatch (ADR-319 D4).
Issue: wrong I5: the Found expected `arg` to be `String` and the program to run, but Part I 2.5 and ADR-319 D4 refuse a path in a hole of an f"…" used as text with NK1201; the expected output is NK1201 at the hole, which is what was built; wrong I7: the f-string's type does not follow its first hole, any path hole makes it fs::Path, and the defect was that the text use through a list item or a let never reached the NK1201 check
Owner: none
Comment: #2326 #2328's fix makes `process::run("cat", [f"{tmp.path()}/p.txt"])` refuse with NK1201 at the hole, as ADR-319 D4 says, not run: write `{tmp.path().to_text()}` (it throws, the path is the system's) for the probe to print `hi`.
Friction: none
Disk freed: none (target/nikaia-project-tests 837M, disk 19G free, no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: 4d804d136fc4187fcb5164dc858528707f2cfba1c895af0e9a1dcfa6e3831c60
