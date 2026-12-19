Result: done
Files: crates/nikaia-compiler/src/comptime_tree.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/comptime_tree.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_name_function_build_holds_only_what_it_reaches.nika tests/compiler/tests/known/a_name_function_build_holds_only_what_it_reaches.stdout tests/compiler/tests/a_name_function_build_holds_only_what_it_reaches.nika tests/compiler/tests/a_name_function_build_holds_only_what_it_reaches.stdout
Commit: A name function's build-time program holds only what it reaches
Body: The build-time run of a `name:` function kept most of the compiler (700 KB of Rust that did not compile, 20x NK1127, lower-std 708 s and failing): the word reach (#3715) read `use std::text` (kept always) as the word `text`, the segment `Attribute` of `meta::Attribute`, a `meta::` attribute's place words (`field`), method names (`.attribute(..)`, which only an impl answers) and enum variant names (the bound kind `Struct` kept `Item`). None of these now reach an item; the run's program is 42 KB. Figures on a `git archive` copy of 6abdd2949, `lower-std --sysroot`, fresh NIKAIA_LOWER_CACHE_SALT: a comment-only change to toml.nika 213.6 s cold, 125.8 s warm; the Found's TomlKey/toml_name change 143.9 s, rc 0 (before: 707.7 s, rc 1, 20 refusals).
Fixes: #3600
Tests: moved known test a_name_function_build_holds_only_what_it_reaches passes --both-settings (gave 2 rustc starts on HEAD's binary, 0 now); filters comptime 34, build_time 9, members 12, grammar_members 12 (--both-settings), a_comptime_is_not_rebuilt 1 (--both-settings), attribute 1: all passed; lower-std fixpoint clean
Gate: green
Deviation: the supervisor's "infer the package once per package" is not built: with the reach fixed, each run holds only the name function and its structs, and the Found's change lowers in about the time lower-std takes without it (143.9 s vs 125.8 s warm, the difference is its first rustc builds)
Found: none
Needs: none
Changelog: Build-time `name:` functions in `members[..]` build a small program: the build-time reach no longer counts std imports and paths, `meta::` attribute places, method names or enum variant names as names of the package's items, so a `name:` function in the compiler package lowers (#3600).
Issue: ok
Owner: none
Comment: none
Friction: the interrupted session left the work only on a wip commit of another branch (d407e935c), re-applied with cherry-pick --no-commit
Disk freed: scratch copy /tmp/claude-scratch/issue-3600/head deleted; target/nikaia-project-tests 477M, / 49G free, no new cache entry over 100 MB
Reviewed: 978a4882449f46330cd726c80cdb5e2951b7f6c49436cfb2aadb352cad5374c7
Pushed: local a22c29c254c33f29acc87728d867c2cdf214600b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
