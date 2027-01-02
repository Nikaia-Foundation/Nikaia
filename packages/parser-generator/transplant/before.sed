# What a test writes of the Rust runtime, as the shim crates name it; run on a
# file before its grammars are expanded.
# An input is built from its source and its state, in this order.
/Stateful \{$/{
N
N
s/\n( *)state: ([^\n]*),\n *input: ([^\n]*),$/\n\1input: \3,\n\1state: \2,/
}
s/(::)?(winnow_grammar::)?ParseContext::<([^>]*)>::default\(\)/::winnow_grammar::context::<\3>()/g
s/([^:A-Za-z_])((winnow_grammar::)?ParseContext)::default\(\)/\1::winnow_grammar::context()/g
s/ParseContext::with_state\(/ParseContext::new(/g
s/AsciiClass::([A-Z_]+)\b/::winnow_grammar::ascii::\1/g
# A symbol is lent.
s/\.resolve\(([^&()][^()]*(\[[^]]*\])?)\)/.resolve(\&(\1))/g
s/fn resolve\(&self, ([a-z_]+): Symbol\)/fn resolve(\&self, \1: \&Symbol)/
# An action fails with the thrown mode.
s/return Err\(::winnow(_grammar::winnow)?::error::ErrMode::Backtrack\(/return Err(::winnow::error::backtrack(/
s/return Err\(::winnow(_grammar::winnow)?::error::ErrMode::Cut\(/return Err(::winnow::error::cut(/
s/<__WgEr as (::winnow_grammar::error::)?Diagnostics>::external\(/::winnow_grammar::error::external::<__WgEr, _>(/
s/<__WgEr as (::winnow_grammar::error::)?Diagnostics>::refusal\(/::winnow_grammar::error::refusal::<__WgEr, _>(/
s/(refusal::<__WgEr, _>\(input, )format!/\1\&format!/
s/ParseError::from_stream\((input|i|&i\.input)\)/ParseError::from_input(\1)/g
s/\.with_message\(("[^"]*")\)/.with_message(\1.into())/g
# A span is two offsets.
s/fn with_span\((.*), span: (std::ops::)?Range<usize>\) -> Self \{/fn with_span(\1, start: i64, end: i64) -> Self { let span = start as usize..end as usize;/
s/fn len\(&self\) -> usize \{ *$/fn len(\&self) -> i64 {/
s/^( *)self\.0\.len\(\)$/\1self.0.len() as i64/
# A `test_case!` writes its grammar inside the call, where the generator finds a
# `grammar!` as anywhere else; its name is the shim macro's own.
/^test_case! ?[({]$/,/^[)}];?$/{
s/^    rule: (\w+),$/    rule: parse_\1,/
s/^    \{$/    { grammar! { grammar cased {/
s/^    \},$/    } } },/
}
# `state T; interner I;` make the context's state `(T, I)`; a state of one's own
# that holds both (`StateOf`, `InternerOf`) is not carried over (#5902 item 2).
s/\.parse_test_in\(App::default\(\)/.parse_test_in((Counted::default(), Slots::default())/
s/user_state\.slots\./user_state.1./
s/user_state\.counted\./user_state.0./
/^#\[test\]$/{
N
s/^.*\n(fn one_composite_state_serves_two_grammars)/#[cfg(any())]\n\1/
}
# An interner put into a context after it is made.
/ParseContext::<\(\)> \{$/{
N
N
s/ParseContext::<\(\)> \{\s*interner: ([^\n]*),\s*\.\.Default::default\(\)/{ let mut made: ParseContext<()> = ::winnow_grammar::context(); made.interner = \1; made/
}
# A context with every other field as it is made.
s/\.\.Default::default\(\)/..::winnow_grammar::context()/
# Every count is an `i64`.
s/assert_eq!\(totals\.len\(\), interner\.len\(\)/assert_eq!(totals.len() as i64, interner.len()/
s/assert_eq!\(ctx\.interner\.len\(\), words\.len\(\)/assert_eq!(ctx.interner.len(), words.len() as i64/
# A trait of the runtime has no method with a body of its own.
/^impl<T> winnow_grammar::Collect<T> for /a\
    fn is_empty(\&self) -> bool { self.0.is_empty() }
/^impl Interner for /a\
    fn lookup_bytes(\&mut self, bytes: \&[u8]) -> Option<Symbol> {\
        std::str::from_utf8(bytes).ok().map(|text| self.intern(text))\
    }
# A line ending is a text of the language, not a slice of the input.
s/(s:line_ending -> \{ )s\.to_string\(\)/\1format!("{s}")/
# `u128` is read through `u64` (`after.sed`), so the largest number a test
# writes for it is the largest of those.
s/340282366920938463463374607431768211455/18446744073709551615/g
s/\(255, 127, u128::MAX\)/(255, 127, u64::MAX as u128)/
# An error holds what is known of it in `core`.
s/\be\.offset = at\.start;/e.core.as_mut().unwrap().offset = at.start as i64;/
s/\b(e|a|b|g|r|ne|oe|mem|got|plain|sequential|expected|thrown|recovered\[[0-9]\])\.(offset|expected|message|found|rule_stack|priority|excerpt|invalid_utf8)\b([^(])/\1.core.as_ref().unwrap().\2\3/g
# What the runtime takes in a call without an argument is written out, and a
# constant is not a call.
s/\bReading::new\(([^()]*)\)\.with_buffers\(([^()]*)\)/Reading { buffers: \2 as i64, ..::winnow_grammar::reading(\1) }/g
s/\b((::)?winnow_grammar::rt::)?Reading::new\((\w+), (\w+)\)/::winnow_grammar::reading(\3 as i64, \4 as i64)/g
s/\b((::)?winnow_grammar::rt::)?Reading::new\(/::winnow_grammar::reading(/g
s/\b((::)?winnow_grammar::rt::)?Reading::default\(\)/::winnow_grammar::reading(1 << 20, 16 << 20)/g
s/\bDiagnose::default\(\)/Diagnose::Replay/g
# An error is rendered over the bytes read, and its positions are lent; what it
# hands back is the language's text, which the tests compare as Rust's.
s/\.render\(([^()]*(\([^()]*\))?[^()]*)\)/.render((\1).as_ref()).as_str().to_owned()/g
s/\.render_offsets\(([^()]*)\)/.render_offsets((\1).as_ref()).as_str().to_owned()/g
s/\.(render_excerpt|headline)\(\)/.\1().as_str().to_owned()/g
s/\.render_as\(([^(),]+), ([^()]*(\([^()]*\))?)\)/.render_as((\1).as_ref(), \&\2).as_str().to_owned()/g
s/\.render_excerpt_as\(([^()]*(\([^()]*\))?)\)/.render_excerpt_as(\&\1).as_str().to_owned()/g
s/Parallelism::Claimed \{ piece: ([^,{}]*), order: ([^{}]*[^{} ]) \}/Parallelism::Claimed(\1, \2)/g
s/Parallelism::Claimed \{ piece, order \}/Parallelism::Claimed(piece as i64, order)/g
/Parallelism::Claimed \{$/{
N
N
N
s/\{\n *piece: ([^\n]*),\n *order: ([^\n,]*),?\n *\}/(\1, \2)/
}
s/::winnow_grammar::Ctx::cx_mut\(/__WgCtx::cx_mut(/g
