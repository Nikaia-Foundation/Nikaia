Result: blocked
Files: none
Commit: none
Body: none
Pushed: none
Tests: probe only, nothing built; target/fast/nikaia current with HEAD ec0d49b74
Gate: green
Deviation: none
Found: the D15 `[allow]` keys with source lists are not built on develop nor on wip/issue-2242: package p with `nikaia.toml` `[package] name = "p" version = "0.1.0"` and `[allow] untrusted-paths-read = ["args"]`, `src/main.nika` `use std::fs` `use std::cli` `fn main() throws { for a in cli::args() { let r = fs::Root::Anywhere; println(fs::read_to_string(a, r)) } }`, `target/fast/nikaia check src/main.nika` prints `[allow]` has no key called `untrusted-paths-read`. The keys are: untrusted-shell, untrusted-sql, untrusted-markup, untrusted-paths-anywhere.`; ADR-raw-sinks-1 D15 says it is accepted with a source list; traced: `allow_keys` in crates/nikaia-std/src/compiler/manifest.nika:46 lists only the four keys and `allow` holds only keys set to `true` (no source lists), same at wip/issue-2242
Found: the NK1308 check (`project_check_let_raw_sinks_through`) is not on develop, only on the unmerged wip/issue-2242 (0254f60c3, "not to merge"); #2302's Done when and steps 1-4 judge each site by that check, so no site can be shown covered on develop
Needs: #2242
Changelog: none
Issue: broke I3: names only Needs #2300 (closed by 7945a9632) but also depends on the D15 manifest keys and the NK1308 check landing on develop, neither of which has an issue named as a dependency; the issue says the check is "built after this" yet its Done when needs it
Owner: none
Comment: #2242 #2302 (paths by proof in the compiler, scripts and packages) waits for the D15 keys (`untrusted-paths-read`/`-write`/`-remove` with source lists, manifest.nika `allow_keys`) and the NK1308 check on develop; neither is built, so #2302 is blocked on them
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: #2242, #2330, #2331
