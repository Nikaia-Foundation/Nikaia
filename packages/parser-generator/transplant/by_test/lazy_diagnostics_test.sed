# A state is copied for the second pass and written into its report.
s/^fn context<S: Default>/fn context<S: Default + Clone + std::fmt::Debug>/
# The two passes are called as every caller calls them: they may wait, and fail
# with what any error is held in.
/^fn runs_under/,/^\}$/{
s/let fast = \|i: &mut ParseInput<'_, u32>\| -> .* \{$/let fast = async |i: \&mut ParseInput<'_, u32>| -> Result<(), Box<dyn std::error::Error>> {/
s/let diagnose = \|i: &mut ParseInput<'_, u32>\| -> .* \{$/let diagnose = async |i: \&mut ParseInput<'_, u32>| -> Result<(), Box<dyn std::error::Error>> {/
s/let all = i\.eof_offset\(\);/let all = i.rest().len();/
s/i\.next_slice\(all\);/rt::ParserInput::advance(i, all as i64);/
s/Err\(ErrMode::Backtrack\((.*)\)\)(,?)$/Err(Box::<dyn std::error::Error>::from(::nikaia_std::error::Thrown::from(ErrMode::Backtrack(\1))))\2/
s/EmptyError\)/EmptyError {})/
s/rt::entry\(&mut stream, fast, diagnose\)/::nikaia_std::rt::exec::settled(rt::entry(\&mut stream, fast, diagnose))/
}
