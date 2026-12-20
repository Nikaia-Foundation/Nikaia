Result: done
Files: crates/nikaia/tests/it/typecheck.rs
Commit: typecheck corpus: a manifest's untrusted-paths-read admits NK1308 as the text_tiers helper does (ADR-raw-sinks-1 D6)
Body: examples/http now carries [allow] untrusted-paths-read; the corpus harness, which reads no manifest, still drew NK1308 at File::new.
Pushed: local b5227afd332923a5fbbc7dc2936eb70805d5fbc6
Tests: typecheck::no_program_in_the_repository_has_a_type_error ok (red on HEAD)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: 80ac37c19b711b17066d264a5234f89e3e478f6cf45a4a0413554ecca1ed33b4
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
