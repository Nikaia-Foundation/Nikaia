# The held parse waits for its buffers (#5901).
s/^    Held,$//
/^        Path::Held => /,/^        \),$/d
s/const PATHS: \[Path; 3\] = \[Path::Blocking, Path::Held, Path::Async\];/const PATHS: [Path; 2] = [Path::Blocking, Path::Async];/
