Result: blocked
Files: none
Commit: none
Body: Dependencies #3632 and #3633 are closed, and at 90c96a6ef the `ref` form of the probe now builds and prints `1 -1 1`. The decided rule (2026-12-12: NK1261 stays silent where `ref` changes the inferred keep) cannot be built in Nikaia alone. NK1261 is emitted by types.nika `types_text_by_ref`, which sees only `parsed.text_views` (text_tiers' views) and the final ledger, and both come in through Rust `crates/nikaia/src/types.rs::check`. Whether a written `ref String` parameter would be kept in its `String` form is known only to keeps inference (keeps.nika `keeps_infer`/`keeps_uses_of` with the argument by value). Its only way out, `KeepsColumn`, is held in Rust (`contracts/mod.rs infer_keeps`, `modules.rs beyond_the_column`), and its findings refuse, they do not warn. So the answer cannot reach NK1261 without a new Rust channel: a set of `param {key} {at}` words from keeps to `types::check`, a new FnContract field, or a second inference on the program with the refs dropped. Nothing is committed. yaml's `named_kind` has been written `s: String` since 72cc516f1.
Fixes: none
Pushed: none
Tests: probes only, target/fast/nikaia at HEAD 90c96a6ef (no compiler commit newer than the binary); no test added, since the expected output waits for the decision
Gate: green
Deviation: none
Found: NK1102 refuses a correct program when a callee's parameter is written `ref String` and the caller joins the tethered result with `??`. The same program with `s: String` on `suffix` builds and prints `1 -1`. Probe: `fn suffix(s: ref String) -> String? sync {\n\treturn s.strip_prefix("!!")\n}\n\nfn named_kind(s: String) -> i64 sync {\n\tlet r = suffix(s) ?? ""\n\treturn r.len()\n}\n\nfn tag_kind(t: String?) -> i64 sync {\n\treturn match t {\n\t\tnull => -1\n\t\ts => named_kind(s)\n\t}\n}\n\nfn main() throws {\n\tprintln(f"{tag_kind("!!int")} {tag_kind(null)}")\n}`. `nikaia run` gives warning NK1261 on `suffix` and error[NK1102] "`named_kind` expects `s` to be a `String` of its own, but you're passing a view of a `String`" at `s => named_kind(s)`, labelled "`named_kind` keeps `s` here" on `let r = suffix(s) ?? ""`. It should print `3 -1`: `--tethers` shows `suffix` borrowing `s` with its result "from the caller's argument for `s`", so `named_kind` can lend `s`. Without `?? ""` (`let r = suffix(s)`, r unused) it builds. The same shape, with core_suffix written `ref`, is what makes the issue's `named_kind` ask for `ref`. Suspected: keeps.nika `keeps_uses_of`, which treats a `??` join over the result of a callee with a written-`ref` parameter as a keep. Settle it by tracing which `Uses.kept` entry it adds.
Needs: #3675 (decision taken on #3338, 2026-12-13: NK1261 silent where the contract keeps the param or the result points into it)
Changelog: none
Issue: wrong I7: the 2026-12-12 decision names types.nika `types_text_by_ref` as the place, but the fact it needs (would the `String` form be kept) is computed only by keeps inference and reaches types.nika through no channel today, so the fix needs Rust plumbing (types.rs, contracts/mod.rs) or a ledger field, which the issue's To build (`the fix in .nika`) does not allow for
Owner: none
Comment: #3338 Rerun 3 at 90c96a6ef: the `ref` form now builds (`1 -1 1`). The rule "NK1261 silent where `ref` changes the inferred keep" needs, in types.nika `types_text_by_ref`, what keeps inference would decide for the `String` form. Only keeps.nika has that, and its `KeepsColumn` is held in Rust (contracts/mod.rs `infer_keeps`), so a Rust channel to types.rs `check`, a FnContract field, or a second inference without the refs is needed. Decide which; it is new Rust under CLAUDE.md. A related false NK1102 (a `??` join over a ref-param callee's result) is filed separately.
Friction: none
Disk freed: none; target/nikaia-project-tests 4.2G, / 6.4G free of 252G, no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Needs: #3675
