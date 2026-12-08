Counted on 2026-12-08 at commit `2c3f7d18c` with Nikaia 0.0.1688 and rustc 1.100.1: each program's instructions with overflow checks off, at `x86-64-v3`, divided by those of the Rust entry. A safe program has no `unsafe` in its own source, and the default build drops only the checks the compiler proves (ADR-prover-checks-v1 D11); an unsafe one may use `unsafe`, such as an `assume` a check is dropped on. The safe row divides by the fastest Rust entry with no `unsafe`, the unsafe row by the fastest entry.

<table class="bench">
<thead><tr><th>problem</th><th>row</th><th>Nikaia program</th><th class="num">tokens</th><th class="num">unsafe</th><th class="num">Rust program</th><th class="num">tokens</th><th class="num">unsafe</th><th class="num">Nikaia ÷ Rust</th></tr></thead>
<tbody>
<tr><td>n-body</td><td>safe</td><td>speed.nika</td><td class="num">1164</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1211</td><td class="num">0</td><td class="num bench-win">0.61</td></tr>
<tr><td>n-body</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">1164</td><td class="num">0</td><td>fastest entry</td><td class="num">1768</td><td class="num">5</td><td class="num bench-loss">1.26</td></tr>
<tr><td>spectral-norm</td><td>safe</td><td>speed.nika</td><td class="num">792</td><td class="num">0</td><td>fastest safe entry</td><td class="num">974</td><td class="num">0</td><td class="num bench-win">0.49</td></tr>
<tr><td>spectral-norm</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">792</td><td class="num">0</td><td>fastest entry</td><td class="num">1012</td><td class="num">7</td><td class="num bench-win">0.81</td></tr>
<tr><td>fannkuch-redux</td><td>safe</td><td>speed.nika</td><td class="num">968</td><td class="num">0</td><td>fastest safe entry</td><td class="num">714</td><td class="num">0</td><td class="num bench-win">0.48</td></tr>
<tr><td>fannkuch-redux</td><td>unsafe</td><td>speed-unsafe.nika</td><td class="num">981</td><td class="num">1</td><td>fastest entry</td><td class="num">954</td><td class="num">4</td><td class="num bench-loss">1.23</td></tr>
<tr><td>binary-trees</td><td>safe</td><td>speed.nika</td><td class="num">237</td><td class="num">0</td><td>fastest safe entry</td><td class="num">502</td><td class="num">0</td><td class="num bench-loss">3.34</td></tr>
<tr><td>binary-trees</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">237</td><td class="num">0</td><td>fastest entry</td><td class="num">502</td><td class="num">0</td><td class="num bench-loss">3.34</td></tr>
<tr><td>fasta</td><td>safe</td><td>speed.nika</td><td class="num">773</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1487</td><td class="num">0</td><td class="num bench-win">0.49</td></tr>
<tr><td>fasta</td><td>unsafe</td><td>speed-unsafe.nika</td><td class="num">790</td><td class="num">1</td><td>fastest entry</td><td class="num">1895</td><td class="num">1</td><td class="num bench-win">0.64</td></tr>
<tr><td>k-nucleotide</td><td>safe</td><td>speed.nika</td><td class="num">624</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1201</td><td class="num">0</td><td class="num bench-win">0.98</td></tr>
<tr><td>k-nucleotide</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">624</td><td class="num">0</td><td>fastest entry</td><td class="num">1201</td><td class="num">0</td><td class="num bench-win">0.98</td></tr>
<tr><td>reverse-complement</td><td>safe</td><td>speed.nika</td><td class="num">907</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1073</td><td class="num">0</td><td class="num bench-loss">1.06</td></tr>
<tr><td>reverse-complement</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">907</td><td class="num">0</td><td>fastest entry</td><td class="num">1966</td><td class="num">4</td><td class="num bench-loss">4.17</td></tr>
<tr><td>json-small</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td></tr>
<tr><td>json-small</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-loss">1.13</td></tr>
<tr><td>json-large</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td></tr>
<tr><td>json-large</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-win">0.61</td></tr>
<tr><td>json-deep</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td></tr>
<tr><td>json-deep</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-win">0.49</td></tr>
</tbody>
</table>

The yaml package against the Rust YAML libraries. Counted on 2026-12-08 at commit `2c3f7d18c` with Nikaia 0.0.1688 and rustc 1.100.1 (`benches/yaml/bench.nika -- 1`, the large input 1 MB): millions of instructions and of mispredicted branches, the Rust programs with overflow checks off; the last column is the instructions with checks off over those of the fastest Rust program of the row's input.

<table class="bench">
<thead><tr><th>input</th><th>program</th><th>own source uses unsafe</th><th class="num">instructions (M), checks on</th><th class="num">mispredicted (M), on</th><th class="num">instructions (M), checks off</th><th class="num">mispredicted (M), off</th><th class="num">off / fastest Rust</th></tr></thead>
<tbody>
<tr><td>small</td><td>yaml::events</td><td>no</td><td class="num">0.6</td><td class="num">0.0</td><td class="num">0.6</td><td class="num">0.0</td><td class="num bench-even">1.01</td></tr>
<tr><td>small</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.10</td></tr>
<tr><td>small</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::events</td><td>no</td><td class="num">286.6</td><td class="num">2.0</td><td class="num">233.6</td><td class="num">1.5</td><td class="num bench-win">0.77</td></tr>
<tr><td>large</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">355.6</td><td class="num">2.4</td><td class="num">1.17</td></tr>
<tr><td>large</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">304.9</td><td class="num">2.1</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::events</td><td>no</td><td class="num">8.6</td><td class="num">0.0</td><td class="num">7.3</td><td class="num">0.0</td><td class="num bench-win">0.82</td></tr>
<tr><td>deep</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">20.6</td><td class="num">0.0</td><td class="num">2.29</td></tr>
<tr><td>deep</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">9.0</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::events</td><td>no</td><td class="num">10.4</td><td class="num">0.0</td><td class="num">9.5</td><td class="num">0.0</td><td class="num bench-win">0.58</td></tr>
<tr><td>scalars</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">38.1</td><td class="num">0.0</td><td class="num">2.34</td></tr>
<tr><td>scalars</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">16.3</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::events</td><td>no</td><td class="num">6.0</td><td class="num">0.1</td><td class="num">5.2</td><td class="num">0.1</td><td class="num bench-win">0.98</td></tr>
<tr><td>suite</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">6.5</td><td class="num">0.1</td><td class="num">1.23</td></tr>
<tr><td>suite</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">5.3</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>small</td><td>yaml::load</td><td>no</td><td class="num">0.7</td><td class="num">0.0</td><td class="num">0.7</td><td class="num">0.0</td><td class="num bench-loss">1.05</td></tr>
<tr><td>small</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">0.8</td><td class="num">0.0</td><td class="num">1.21</td></tr>
<tr><td>small</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">0.7</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::load</td><td>no</td><td class="num">429.3</td><td class="num">3.4</td><td class="num">395.6</td><td class="num">2.7</td><td class="num bench-win">0.97</td></tr>
<tr><td>large</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">579.8</td><td class="num">3.7</td><td class="num">1.43</td></tr>
<tr><td>large</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">406.4</td><td class="num">3.2</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::load</td><td>no</td><td class="num">10.3</td><td class="num">0.0</td><td class="num">9.5</td><td class="num">0.0</td><td class="num bench-win">0.73</td></tr>
<tr><td>deep</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">26.0</td><td class="num">0.0</td><td class="num">1.99</td></tr>
<tr><td>deep</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">13.1</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::load</td><td>no</td><td class="num">11.7</td><td class="num">0.1</td><td class="num">10.4</td><td class="num">0.1</td><td class="num bench-win">0.68</td></tr>
<tr><td>scalars</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">37.3</td><td class="num">0.0</td><td class="num">2.44</td></tr>
<tr><td>scalars</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">15.3</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::load</td><td>no</td><td class="num">6.4</td><td class="num">0.1</td><td class="num">5.9</td><td class="num">0.1</td><td class="num bench-even">1.01</td></tr>
<tr><td>suite</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">8.6</td><td class="num">0.1</td><td class="num">1.47</td></tr>
<tr><td>suite</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">5.8</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>nikaia_yaml::from_str</td><td>no</td><td class="num">399.1</td><td class="num">3.3</td><td class="num">362.6</td><td class="num">2.9</td><td class="num bench-win">0.88</td></tr>
<tr><td>large</td><td>serde_yaml::from_str</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">410.7</td><td class="num">2.7</td><td class="num">1.00</td></tr>
</tbody>
</table>

1BRC, the whole run of 200 000 rows. Counted on 2026-12-08 at commit `2c3f7d18c` with Nikaia 0.0.1688 and rustc 1.100.1 (`benches/brc/brc.nika -- 200000 --tsv`): millions of instructions and of mispredicted branches at 1 and 16 codegen units, the Nikaia programs on one core, the human-written ones on every core; a safe program has no `unsafe` in its own source, an unsafe one may use it; each ratio is the instructions over those of the fastest Rust program at the same setting (the C++ entry `human-lehuyduc` is not one).

<table class="bench">
<thead><tr><th>program</th><th>safe or unsafe</th><th class="num">instructions (M), 1 unit</th><th class="num">mispredicted (M), 1 unit</th><th class="num">÷ fastest Rust, 1 unit</th><th class="num">instructions (M), 16 units</th><th class="num">mispredicted (M), 16 units</th><th class="num">÷ fastest Rust, 16 units</th></tr></thead>
<tbody>
<tr><td>1brc.nika</td><td>safe</td><td class="num">34.5</td><td class="num">0.2</td><td class="num bench-loss">1.21</td><td class="num">37.3</td><td class="num">0.2</td><td class="num bench-loss">1.34</td></tr>
<tr><td>naive.nika</td><td>safe</td><td class="num">74.7</td><td class="num">1.2</td><td class="num bench-loss">2.62</td><td class="num">75.4</td><td class="num">1.2</td><td class="num bench-loss">2.70</td></tr>
<tr><td>fast.nika</td><td>safe</td><td class="num">21.0</td><td class="num">0.1</td><td class="num bench-win">0.74</td><td class="num">21.1</td><td class="num">0.0</td><td class="num bench-win">0.76</td></tr>
<tr><td>fast-unsafe.nika</td><td>unsafe</td><td class="num">19.4</td><td class="num">0.0</td><td class="num bench-win">0.68</td><td class="num">19.5</td><td class="num">0.0</td><td class="num bench-win">0.70</td></tr>
<tr><td>naive</td><td>safe</td><td class="num">127.5</td><td class="num">1.7</td><td class="num">4.47</td><td class="num">134.8</td><td class="num">1.8</td><td class="num">4.84</td></tr>
<tr><td>ai1</td><td>unsafe</td><td class="num">51.6</td><td class="num">0.8</td><td class="num">1.81</td><td class="num">59.7</td><td class="num">0.8</td><td class="num">2.14</td></tr>
<tr><td>ai2</td><td>unsafe</td><td class="num">31.5</td><td class="num">0.1</td><td class="num">1.10</td><td class="num">31.5</td><td class="num">0.1</td><td class="num">1.13</td></tr>
<tr><td>human-beowolx</td><td>unsafe</td><td class="num">28.6</td><td class="num">0.1</td><td class="num">1.00</td><td class="num">27.9</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>human-sheplu</td><td>unsafe</td><td class="num">31.8</td><td class="num">0.1</td><td class="num">1.11</td><td class="num">32.0</td><td class="num">0.1</td><td class="num">1.15</td></tr>
<tr><td>human-automataia-v20</td><td>safe</td><td class="num">39.1</td><td class="num">0.3</td><td class="num">1.37</td><td class="num">40.8</td><td class="num">0.3</td><td class="num">1.47</td></tr>
<tr><td>human-automataia-v16</td><td>unsafe</td><td class="num">44.3</td><td class="num">0.2</td><td class="num">1.55</td><td class="num">44.3</td><td class="num">0.2</td><td class="num">1.59</td></tr>
</tbody>
</table>

Our solver against z3 and cvc5. Counted on 2026-12-08 at commit `2c3f7d18c` with Nikaia 0.0.1688 against z3 4.15.4 and cvc5 1.4.2 (`scripts/solver.nika -- compare --instructions --tsv --files tests/solver/sample`, the 50-file sample, callgrind): per SMT-LIB logic the median millions of instructions over the files all three solve, ours divided by z3's and by cvc5's, and the files each answered wrongly. Our solver's own source uses no `unsafe`; z3 and cvc5 are C++, which has no safe subset.

<table class="bench">
<thead><tr><th>logic</th><th class="num">ours (M)</th><th class="num">z3 (M)</th><th class="num">cvc5 (M)</th><th class="num">ours ÷ z3</th><th class="num">ours ÷ cvc5</th><th class="num">wrong answers</th></tr></thead>
<tbody>
<tr><td>QF_LIA</td><td class="num">7.0</td><td class="num">24.4</td><td class="num">50.2</td><td class="num bench-win">0.29</td><td class="num bench-win">0.14</td><td>none</td></tr>
<tr><td>QF_LRA</td><td class="num">1.0</td><td class="num">9.0</td><td class="num">17.5</td><td class="num bench-win">0.11</td><td class="num bench-win">0.06</td><td>none</td></tr>
<tr><td>all</td><td class="num">2.0</td><td class="num">14.2</td><td class="num">18.8</td><td class="num bench-win">0.14</td><td class="num bench-win">0.11</td><td>none</td></tr>
</tbody>
</table>
