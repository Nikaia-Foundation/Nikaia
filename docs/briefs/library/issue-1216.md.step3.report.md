Result: done
Files: packages/parser-generator/nikaia.derived packages/parser-generator/nikaia.lock packages/parser-generator/src/analysis.nika packages/parser-generator/src/codegen.nika packages/parser-generator/src/codegen_edge.nika packages/parser-generator/src/codegen_expr.nika packages/parser-generator/src/codegen_fixed.nika packages/parser-generator/src/codegen_rule.nika packages/parser-generator/src/codegen_stream.nika packages/parser-generator/src/codegen_variants.nika packages/parser-generator/src/first_bytes.nika packages/parser-generator/src/frame.nika packages/parser-generator/src/model.nika packages/parser-generator/src/parser.nika packages/parser-generator/src/rust.nika packages/parser-generator/src/streams.nika packages/parser-generator/src/transplant.nika packages/parser-generator/src/validator.nika
Commit: parser-generator: the sources in nikaia fmt's style
Body: Format only, apart from the port of winnow-grammar fd0ec50 that follows: the package was written before lines were broken at 100 columns.
Part: #1216
Changelog: none

Reviewed: 84f4d8cebdfb8f8baa697f83d837336a80880bfe6c2242f3e7d75bb0c6dc599d
Pushed: local 983349ed50095c989851336a5b3ba1fe16a1e05e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
