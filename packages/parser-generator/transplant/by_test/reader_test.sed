# Every offset and every size is an `i64`.
s/\.offset, at,/.offset, at as i64,/
s/\.offset > line,/.offset > line as i64,/
s/::reading\(block, /::reading(block as i64, /
