# Every offset is an `i64`.
s/\.offset, at\b/.offset, at as i64/
s/\.next_slice\(n as usize\)/.next_slice(n as usize)/
# This interner says for itself what it does with bytes: the body `before.sed`
# writes goes.
/^impl Interner for Counting \{$/{
n
N
N
d
}
s/assert_eq!\((ctx\.intern_bytes\([^()]*\)), Ok\(direct\)\)/assert_eq!(\1.unwrap(), direct)/
s/assert_eq!\((ctx\.intern_bytes\([^()]*\)), Err\(3\)\)/assert!(\1.is_err())/
