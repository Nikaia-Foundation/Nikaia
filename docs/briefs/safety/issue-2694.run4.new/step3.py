C='/home/user/Nikaia/crates/nikaia-std/src/compiler/'
def rep(f,old,new,count=1):
    p=C+f; s=open(p).read()
    assert s.count(old)==count,(f,old[:60],s.count(old))
    open(p,'w').write(s.replace(old,new))
# prover_walk: the check id
rep('prover_walk.nika','''pub fn raw_check_option() -> i64 sync {
    return -3
}
''','''pub fn raw_check_option() -> i64 sync {
    return -3
}

/// The check a list of arguments of `process::run` stands for in
/// `raw_paths` (D18, #2694): `process::is_operand` of each element, a list
/// bound or handed through a parameter, which no literal shows.
pub fn raw_check_options() -> i64 sync {
    return -4
}
''')
# a list handed to a parameter that is no text
rep('prover_walk.nika','''            if !(function.texts.get(sink.index) ?? false) {
                raw_sink_part(walk, sink, shown, first, span, scope, at, program, words, library, holes_of, ask, written_of)
                continue
            }''','''            if !(function.texts.get(sink.index) ?? false) {
                raw_sink_checked_part(walk, sink, shown, first, all[sink.index], raw_check_options(), raw_sink_option_checked(walk, at), raw_sink_unchecked_option_note(), span, scope, at, program, words, library, holes_of, ask, written_of)
                continue
            }''')
rep('prover_walk.nika','''            let sink = ParamSink { index: -1, kind: "options", sink: "the arguments of `process::run`, each of which the program may read as an option", operation: "", root_part: false, guard: "" }
            raw_sink_part(walk, sink, f"{sink.sink}{through}", list, span, scope, at, program, words, library, holes_of, ask, written_of)''','''            let sink = ParamSink { index: -1, kind: "options", sink: "the arguments of `process::run`, each of which the program may read as an option", operation: "", root_part: false, guard: "" }
            // **A list bound or handed on is checked element by element
            // where it runs** under `warn` (#2694): its elements are not
            // in sight, so each is asked `process::is_operand` at the call.
            raw_sink_checked_part(walk, sink, f"{sink.sink}{through}", list, list, raw_check_options(), raw_sink_option_checked(walk, at), raw_sink_unchecked_option_note(), span, scope, at, program, words, library, holes_of, ask, written_of)''')
# emit
rep('emit_expr.nika','''        let lent = check == raw_check_option() && out.take_lend()''','''        let each = check == raw_check_options()
        let lent = (check == raw_check_option() || each) && out.take_lend()''')
rep('emit_expr.nika','''        if check == raw_check_option() {
            // `identity(…)`''','''        if check == raw_check_option() || each {
            // `identity(…)`''')
rep('emit_expr.nika','''            out.push(") { __value => { let __part = ::std::string::ToString::to_string(&__value); if nikaia_std::process::is_operand(&__part) { Ok(__value) } else { Err(nikaia_std::io::IoError::Other(::std::format!(\\"an argument of process::run that the program may read as an option: {}\\", nikaia_std::text::escape_control(&__part)))) } } }")''','''            // A list (`each`) asks each element; the first refused names it.
            if each {
                out.push(") { __value => { let __refused = __value.iter().map(|__item| ::std::string::ToString::to_string(__item)).find(|__part| !nikaia_std::process::is_operand(__part)); match __refused { None => Ok(__value), Some(__part) => Err(nikaia_std::io::IoError::Other(::std::format!(\\"an argument of process::run that the program may read as an option: {}\\", nikaia_std::text::escape_control(&__part)))) } } }")
            } else {
                out.push(") { __value => { let __part = ::std::string::ToString::to_string(&__value); if nikaia_std::process::is_operand(&__part) { Ok(__value) } else { Err(nikaia_std::io::IoError::Other(::std::format!(\\"an argument of process::run that the program may read as an option: {}\\", nikaia_std::text::escape_control(&__part)))) } } }")
            }''')
print("ok")
