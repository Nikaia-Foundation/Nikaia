# Every offset is an `i64`.
s/\.offset,( |$)/.offset as usize,\1/
