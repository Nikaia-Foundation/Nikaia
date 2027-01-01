# A frame is two offsets, and every count is an `i64`.
s/^use winnow_grammar::rt::frames;$/use std::ops::Range;/
/^fn pieces\(input: &str, n: usize\)/i\
fn frames(input: \&str, boundary: \&str, n: usize) -> Vec<Range<usize>> {\
    winnow_grammar::rt::frames(input.as_bytes(), boundary.as_bytes(), n as i64)\
        .into_iter()\
        .map(|(start, end)| start as usize..end as usize)\
        .collect()\
}\

# The language has no value a type has by itself.
/assert_eq!\((Order|Parallelism)::default\(\), /d
