Result: done
Files: crates/nikaia/src/project.rs crates/nikaia/tests/it/c_library.rs
Commit: The rustc wrapper reads the manifest's [allow], so an admitted path from outside is not opened as under Dir(".") (ADR-raw-sinks-1 D7)
Body: wrapper_lower built its Settings from the environment, whose allow list is empty, so a library's pub extern fn reading Root::Anywhere under [allow] untrusted-paths-read = true was still confined and threw Outside (c_library C, Python, Node tests). It now sets words.allow from the manifest as Settings::resolve does; the c_library test packages carry the key (the library reads caller paths on purpose, D6).
Pushed: local 066a432bbf015f7af680a264c78f4a70aef6d8af
Tests: c_library:: (6 ok), text_tiers::the_http (ok); fail before: python/c/node c_library tests red on HEAD
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Raw sinks: a package built through the rustc wrapper (a library) honours the manifest's [allow] keys for paths from outside (ADR-raw-sinks-1 D7).
Issue: complete
Reviewed: 62fd4ae5b995699e5b5441a70db92b5e25699b950d76fc59b30232d945f54883
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
