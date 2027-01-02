# A list of names is one of the language.
s/rules: vec!\["([a-z_]*)", "([a-z_]*)"\],/rules: ["\1", "\2"].into_iter().map(Into::into).collect(),/
