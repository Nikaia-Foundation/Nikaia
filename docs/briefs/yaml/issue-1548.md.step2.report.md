Result: partial
Files: benches/yaml/events/events.nika
Commit: yaml bench: the events program appends to its output as the Rust programs do
Body: events.nika built a props String and an f-string per event and an escaped copy per scalar; events_saphyr.rs and events_libyaml.rs append each piece to the output. The program now appends too (escaped and props write onto out), so the row counts the parser, not a String per event: events.off large 5753.8M -> 4494.9M, deep 164.1M -> 140.6M, scalars 220.2M -> 210.8M (callgrind, checks off); output byte-identical on small, deep, scalars and large. Length 416 -> 550 tokens (saphyr-parser 616).
Part: #1548
Changelog: yaml bench: the events program appends each event to its output as the Rust programs do, not through a String per event
Reviewed: 8096fbff1d231e8dfc749032e0e8d4cf420d728a97141958e37efb6c7f0014fa
Pushed: local 6a21c8f59c768e7950ae24986e8f5b6824d14538
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
