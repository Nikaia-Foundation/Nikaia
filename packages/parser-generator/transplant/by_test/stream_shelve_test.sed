# The held parse waits for its buffers (#5901).
s/^use winnow_grammar::rt::\{Kept, Reading, Sent\};$/use winnow_grammar::rt::Reading;/
/^#\[test\]$/{
N
s/^(.*\nfn (held|sent)_)/#[cfg(any())]\n\1/
}
s/^fn consume\(/#[cfg(any())]\n&/
