Result: blocked
Files: none
Commit: none
Pushed: none
Tests: probe run on fbf32d15f's tree (target/fast/nikaia, one emit commit older than HEAD, winnow-grammar pin unchanged at a310181): `struct Item { word: String }` / `grammar Words { @stream entry rule items -> Item = item*  rule item -> Item = "[" w:until("]") "]" ";" -> { Item { word: w } } }` / `fn kept(text: String) -> i64 throws { let mut kept: Vec[Item] = []; for it in Words::items(text) { kept.push(it.clone()) }; return kept.len() as i64 }` with main printing kept("[a];[b];") gives NK1343 "Rustc output: borrowed data escapes outside of closure" at 10:36 `kept.push(it.clone())`, exit 101; should print 2 (ADR-grammar-typed-read-v1 D7)
Gate: green
Deviation: none
Found: a @stream item that views its input cannot be kept past its turn (probe in Tests:, still NK1343 today); traced by the supervisor on a310181: winnow-grammar winnow-grammar-macros/src/codegen/stream.rs writes `each: impl for<'a> FnMut(&Item<'a>)` for parse_<rule>_slice_each and __wg_<rule>_whole_each, items come from Stream::items over Held<'w,K,S> with a per-call window lifetime; the fix lives in the external winnow-grammar repo (an items_in_place path with Held<'c,..>, then each: impl FnMut(&Item<'c>)) plus a new rev in Cargo.toml, which this checkout cannot build or push
Needs: #2417 (the supervisor's 2026-11-22 comment orders this after "yaml: events and nodes refer to their scalars in the input", still open); supervisor builds the fix in winnow-grammar and bumps the pin
Changelog: none
Issue: broke I9: the fix is a change in the external winnow-grammar repository that the supervisor's comment reserves to itself ("The supervisor builds it in winnow-grammar, then bumps the pin"), so the issue should not be queued for a builder; its To build names no Nikaia-side step
Comment: #2741 Probe re-run 2026-11-30 on fbf32d15f (pin a310181): still NK1343 "borrowed data escapes outside of closure" at `kept.push(it.clone())`. Nothing to build in this checkout until winnow-grammar has the in-place item path and the pin moves; waits for #2417 per the 2026-11-22 order.
Friction: probe.nika refuses a --file outside the working directory (scratchpad path), copy needed under target/
Disk freed: removed target/probe-2741
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Needs: #2417, #2979
