Result: done
Files: crates/nikaia-std/src/io.rs
Commit: std: standard output's descriptor is a Unix call, Unsupported elsewhere
Body: Fd::file takes standard output's descriptor through stdout_file, one platform call (ADR-platform-layer-v1): AsFd under cfg(unix), io::ErrorKind::Unsupported off Unix, so std compiles for wasm32-unknown-unknown (ADR-037 D1, ADR-284 D25). Whether a program reaches it there is #4148's refusal. Part of #4146.
Part: #4146
Reviewed: e5837fe70e691bbe681894180731118e7865e7a53a481555a8cf4e87d9ea110c
Pushed: local db99e31a41e5ab7436c1f118f25afa75526d5495
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
