# The text left over is asked for, and a place is two offsets.
s/let rest: &str = &i\.input;/let rest: \&str = i.rest();/
s/from_stream\(&i\.input\)/from_input(i)/
s/from_input\(&i\.input\)/from_input(i)/
s/rt::span_at\(i, at\.\.at\)\.start/rt::span_at(i, at as i64, at as i64).0 as usize/
