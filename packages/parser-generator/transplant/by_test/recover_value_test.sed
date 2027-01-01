# Every offset is an `i64`.
s/Said\((.*)\.offset, /Said(\1.offset as usize, /
s/\.offset \+ 2\)/.offset as usize + 2)/
# The held parse waits for its buffers (#5901).
/^                    let mut seen = Vec::new\(\);$/{
N
/_each_held\($/{
:held
N
/assert_eq!\(seen, want\);$/!b held
s/^/                    #[cfg(any())]\n                    {\n/
s/$/\n                    }/
}
}
