# An emit through the context itself is refused by its type now, not by a panic.
/^grammar! \{$/{
N
/grammar Raw/{
:raw
N
/\n\}$/!b raw
d
}
}
/^#\[test\]$/{
N
/should_panic/{
s/^/#[cfg(any())]\n/
}
}
s/assert!\(!c\.emit\("after"\.to_string\(\)\)\);//
# The held parse waits for its buffers (#5901).
/^                \/\/ The held parse takes its steps the same way\.$/,/^                \}$/{
s/^( *)\/\/ The held parse.*$/\1#[cfg(any())]\n\1{/
s/^                \}$/                }\n                }/
}
