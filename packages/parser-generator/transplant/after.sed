# The integer widths Nikaia does not offer are read as the widest that is, and
# narrowed.
s/__wg ?:: ?dec_(u?int)(__sync)? ?:: ?< ?_ ?, ?(usize|isize|i8|i16|u16|i128|u128) ?,/::winnow_grammar::rt::narrow_dec_\1::<_, \3,/g
# The tests read from Rust's `Read` and from the backend's `AsyncRefill`; the
# shims stand between these and the runtime's `Source` and `AsyncSource`.
s/impl __wg ?:: ?Source/impl ::std::io::Read/g
s/\( ?__wgl_reader ?, ?__WgLent/(::winnow_grammar::ByRead(__wgl_reader), __WgLent/g
s/impl __wg ?:: ?AsyncSource/impl ::winnow_grammar::rt::AsyncRefill/g
s/\. ?refill ?\( ?&? ?mut source ?\)/.refill(\&mut ::winnow_grammar::ByRefill(\&mut source))/g
s/fold_reader(__sync)? ?\( ?&? ?mut __wgl_reader ?,/fold_reader\1(\&mut ::winnow_grammar::ByRead(\&mut __wgl_reader),/g
