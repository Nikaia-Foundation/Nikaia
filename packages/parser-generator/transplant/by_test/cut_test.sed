# An input is built by a function, here inside of a macro of the test.
/let mut input = ParseInput::<\(\)> \{$/{
N
N
N
s/\{\n *state: (.*),\n *input: (.*),\n *\};/::winnow::stream::input(\2, \1);/
s/let mut input = ParseInput::<\(\)> ::/let mut input: ParseInput<()> = ::/
s/\{\n *input: (.*),\n *state: (.*),\n *\};/::winnow::stream::input(\1, \2);/
s/let mut input = ParseInput::<\(\)> ::/let mut input: ParseInput<()> = ::/
}
