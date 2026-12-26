Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs tests/accepted/cross_package.out tests/accepted/cross_package/app/src/main.nika tests/accepted/cross_package/tags/src/main.nika
Commit: A struct of views lent to a dependency's function is not kept by the call
Body: A local struct of views handed to a dependency's free function named by its path (`tags::counted(host, 2)`) counted as kept by the call although the function's ledger entry says it keeps nothing, and drew NK2302; a function of the same package was already read (#1152). views.nika now reads the dependency's entry in the package's merged ledger. Test: the cross_package fixture of tests/accepted, refused with NK2302 by the compiler before this commit.
Part: #4183
Changelog: A struct of views lent to a function of a dependency that keeps nothing of it compiles instead of drawing NK2302.
Reviewed: ceccfb7012fb592bc16e99cda184c39c026bf9464b4bfad8e4584999f49cdfa8
Pushed: local cbc05e64220673c598f78436d1ca197ef9547ec0
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
