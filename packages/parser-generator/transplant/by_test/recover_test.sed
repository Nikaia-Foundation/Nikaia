# Every offset is an `i64`, what a parse recovered from is a list of the language.
/fn said\($/,/^    \}$/{
s/r\.map_err\(\|e\| \(([^,]*)\.offset, /r.map_err(|e| (\1.offset as usize, /
s/cx\.recoveries,/cx.recoveries as usize,/
s/\|e\| \(([^,]*)\.offset, /|e| (\1.offset as usize, /
}
