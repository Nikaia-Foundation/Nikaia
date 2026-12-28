# A limit on how deep a parse nests: `#[depth]`

For Nikaia #4794. A rule that reaches itself recurses with its input, so an
input nested deep enough overflowed the stack and ended the process.

`#[depth]` on a rule gives every entry point a second copy with the suffix
`_depth` that takes a limit (`parse_<rule>_depth(500)`,
`parse_<rule>_reader_each_depth(reader, &mut context, 500, reading, each)`).
One level more is a parse error where it begins; no alternative and no
`recover(…)` goes on past it. All rules of a cycle count together. ADR 32 has
the reasons, `SYNTAX.md` the use.

An entry without a limit is compiled without the count. callgrind, before and
after, is equal but for start-up noise for `cut_profile`, `stream_profile` and
a grammar of nested lists, with the attribute and without.

`tests/ui/state.rs` and `tests/ui/emit.rs` fail with rustc 1.101 on `main` too
(the compiler's wording changed); this change leaves their `.stderr` alone.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
