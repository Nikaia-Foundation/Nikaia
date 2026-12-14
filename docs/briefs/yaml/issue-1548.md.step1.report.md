Result: partial
Files: packages/yaml/src/main.nika packages/yaml/tests/bounds.stdout packages/yaml/nikaia.derived packages/yaml/nikaia.lock packages/yaml/nikaia.proofs
Commit: yaml: scan a line's spaces once in Blanks, hand back a plain scalar with nothing to fold as its raw text
Body: Blanks tried Blank, then LastBlank's two alternatives, each scanning the line's indentation again, on every line with content that ends a node; one rule now counts the spaces once and the alternatives after them fail at the first character (FsBreak keeps its own Blank, which needs a line break). fold returned the raw text through a byte loop and a from_utf8 of a slice of it; with no break or quote it hands back the raw text. Callgrind, events.off of benches/yaml at HEAD, checks off: deep 185.7M -> 164.1M, large 5887.1M -> 5753.8M, scalars 220.2M -> 220.2M; outputs byte-identical on small, deep, scalars and large. bounds.stdout: line numbers only.
Part: #1548
Changelog: yaml: the spaces of a line between nodes are scanned once, a plain scalar with nothing to fold is handed back as written (deep -12 % instructions for the events)
Reviewed: 455eb17d60e138a92a665f79aaeb63c0a55958a51f39ec7aa8831ad36f35e8da
Pushed: local b346065e9981ea6c2ae7277a7d10c75ebaedb796
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
