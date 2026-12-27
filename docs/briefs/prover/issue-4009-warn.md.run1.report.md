Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none run; nothing built or committed (dependency #3974 closed; item 1 is already on develop as "The --bounds report names the pub field another package may write ...")
Gate: green
Deviation: none
Found: item 2 of #4009 leaves the NK1316 setting undecided: the issue says "behind a `warn` setting first", and the supervisor's comment reserves NK1316 "hinter einer `warn`-Einstellung", but neither names the key, its words or its default. The candidates change the result and the spec (13.3): (a) a new `[build]` key, e.g. `opened-fields = "allow" | "warn"` (default `allow`, a cache-key dimension with a `--opened-fields` flag like `--unproved-checks`); (b) a third word `warn` for `unproved-checks` (NK1316 at the sites resting on a pub field, so that item 4's "once proofs are required" becomes `unproved-checks = "error"`, whose NK1313 path in `crates/nikaia/src/bounds_report.rs` `unproved` passes `opened: BTreeMap::new()` today); (c) always on, as D3's text "the build warns at that site" reads, which runs the second, book-less walk (`proven_opened`, the whole bounds walk again) in every build of a library with an unproved index, `lower-std` included (10+ minutes when std is re-proved); no decision yet
Needs: supervisor decision: the setting that gates NK1316 (key name, words, default, whether it is a cache-key dimension and gets a command-line flag), and whether the build may pay for the second walk when the setting is off
Changelog: none
Issue: broke I9: item 2 stages a new warning "behind a `warn` setting" but neither names the setting nor says `no decision yet` (I9: "the issue names the setting or says `no decision yet`"); and item 2 names no cost limit for the second walk, though `proven_opened` re-runs the whole bounds walk
Comment: #4009 Item 2 waits for a decision on the setting behind NK1316: a new `[build]` key (e.g. `opened-fields = "allow"|"warn"`), a `warn` word for `unproved-checks` (item 4's error then being `unproved-checks = "error"`, whose NK1313 path could take the same `opened` map), or always on (a second whole bounds walk in every library build with an unproved index). The warning itself can read the `opened` map of `proven_opened`, as the `--bounds` report does.
Friction: none
Disk freed: none; target/nikaia-project-tests 568M, / 44G free of 252G, no new cache entries
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4092
