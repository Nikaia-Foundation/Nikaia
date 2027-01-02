# Every offset is an `i64`.
/^ *at,$/s/at/at as i64/
s/\.offset, at,/.offset, at as i64,/
