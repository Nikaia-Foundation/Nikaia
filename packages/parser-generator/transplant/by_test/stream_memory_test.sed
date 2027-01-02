# Every size is an `i64`.
s/let bound = (.*);/let bound = (\1) as usize;/
