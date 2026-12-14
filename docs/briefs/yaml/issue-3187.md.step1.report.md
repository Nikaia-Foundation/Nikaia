Result: done
Files: crates/nikaia-std/src/index.rs tests/compiler/tests/a_coalesce_over_optional_text_of_either_kind_is_a_view.nika tests/compiler/tests/a_coalesce_over_optional_text_of_either_kind_is_a_view.stdout
Commit: A String? of either kind read with a literal after `??` is a view of text, not a rustc NK1343 (ADR-text-representation-v2 D14)
Body: `index::Or` had no `Or<&str>` for `&Option<EitherText>` or `Option<&EitherText>`, so `(all[0] ?? "-")` over a list of mixed `String?` met rustc's "expected `&EitherText`, found `&str`". Two impls beside the `String` and `Held` ones. Part of #3187, met on its path.
Changelog: none
Reviewed: 6847920852a9c38c85752bd3d586634a6b6de39fb55f01225bced16c7c53222a
Pushed: local c91a0a82d5745fe59de2a64c645db64f99053764
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
