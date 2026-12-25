1. No single step dominated. Most of the run went on finding out whether a malformed value could be refused with its line: reading `packages/toml`, then ADR-grammar-typed-read-v2, then two probes. The whole run was about eight tool rounds.
2. That a value's own rule (`text::FromText`, D16/D17) is decided but not built, and that #1020 holds it. Also that `toml::read` gives positions only for missing, unknown and repeated fields and for values of the wrong type.
3. Useful: the byte-equal probe of D1's example, the `FromText` probe, the "not hex" probe and `pre-push.nika`. Partly wasted: the first `State` enum probe, which D13 answers, and one probe rerun because I left out the root argument of `fs::read_to_string`. No build, clippy, `lower-std` or `nikaia test` was run.
4. In the brief: probe each refusal the issue asks for against the reader it names before setting it `ready`. One bad `commit` value would have shown the gap.
5. What the issue lacked:
   - `broke I9`: the dependency on #1020 is not named.
   - `rules-gap`: `tools/registry/index.nika` is to be shared by three tools, but no manifest or source directory is named. I inferred the need for a package from the facts and did not test it.
   - `rules-gap`: it does not say how a refusal between two versions (out of order, twice) gets its line.
   - `knowledge: Packages | toml::read[T] keeps no position for a value it accepted, so a check made after the read cannot name a line.`
6. Traps:
   - `Fact: Packages | toml::read[T] has no arm for an enum (NK1250); a struct of optional fields, state = { yanked = "..." }, reads and writes today.`
   - `Fact: Core | A Part II paragraph may end in "Decided, not built yet", so probe a form found in the specification before planning on it.`
7. For the registry area:
   - `Fact: Registry | The index file's format is in ADR-registry-1 D1 (dfe97968, 2026-12-25, local commit); its two-version example is byte-equal through toml::read and toml::write (scratch probe, 2026-12-25).`
   - `Fact: Registry | The reader's refusals of a malformed hash, commit or name with their line wait for #1020 and then an arm T: FromText in the Value rule of packages/toml/src/main.nika.`
