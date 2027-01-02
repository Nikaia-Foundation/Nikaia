# The comparison with the backend's own functions: there is no backend.
s/^use winnow_grammar::rt::.*$//
/^\/\/\/ What a parse did/,/^grammar! \{$/{
/^grammar! \{$/!d
}
