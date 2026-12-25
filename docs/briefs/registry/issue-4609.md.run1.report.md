Result: partial
Files: docs/specification/adr/adr-registry-1.md
Commit: ADR-registry-1 D1: the format of the registry's index file
Body: Item 1 of the issue. TOML: `[package]` with `name` and `owners`, one `[[version]]` table per version in ascending semver order, the fields in a fixed order, `state = { yanked = "<reason>" }` or `{ removed = "<reason>" }`, and the path `ba/base85n.toml`. `state` is written so because it reads today as a struct of two optional fields and is also the form ADR-grammar-typed-read-v2 D13 gives an enum with payloads. Left: item 2 (reader and writer) and item 3 (adding a version).
Part: #4609
Tests: the example in D1 read by `toml::read[File]` and written by `toml::write` in a scratch package: 2 versions, byte-equal; no test program added, since no code was; pre-push green; no build, clippy or lower-std run, since only an ADR changed
Gate: green
Deviation: items 2 and 3 not built: a refusal of a malformed value "with the line and the field" has no line to name with `toml::read` as it is
Found: no decision yet: a value read by `toml::read[T]` carries no position, so a rule between two values cannot name a line. Probe, package with `[package] name = "p"`, `version = "0.1.0"`, `nikaia run`: `use toml⏎struct Version { version: String, }⏎struct File { version: Vec[Version], }⏎fn main() throws {⏎let f = toml::read[File]("[[version]]\nversion = \"0.2.0\"\n[[version]]\nversion = \"0.1.0\"\n")⏎for v in f.version { println(v.version) }⏎}` prints 0.2.0 and 0.1.0, exit 0, and `v` holds nothing that says line 4. Expected: a way for the program to refuse the second version at line 4 (#4609 item 2, "versions out of order or twice", with the line). ADR-grammar-typed-read-v2 D16's `FromText` does not give it, since its rule sees one value only.
Needs: none
Supervisor: 2026-12-25: split off as issue 5377, which waits for the grammar rules in traits; the run named: #1020 (ADR-grammar-typed-read-v2 D16, D17: `impl text::FromText for Hash { rule from_text -> Hash = ... }`, and then the arm `T: FromText` in the `Value` rule of `packages/toml`), which gives the malformed hash, commit and name their line; today the `impl` stops at "Expected `}` here, but found `rule`", and `commit = "not hex"` is read as it stands. Supervisor decision: how a refusal between two versions (out of order, twice) names its line, or that it names the version and the field instead
Changelog: none
Issue: broke I9: its dependency on #1020 (a value's own rule in a typed read) was not named, so the run was queued before it could finish; rules-gap: item 2 names one file `tools/registry/index.nika`, but `registry check`, `publish` and the page generator can share it only as a package, so the issue should name the manifest and the source directory
Friction: #1020 holds a decision made on 2026-11-03 and still carries the label `decision`, for want of a *To build* and a *Done when*, so what waits for it has nothing queued
Disk freed: none
Reviewed: db95ec8805036087e26092b904884a0fc5eaee6e3cda382aee1eb909708063a4
Pushed: local dfe97968a43a73c02987cdf9b7bbe9bc892bffbf
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
Needs: none
