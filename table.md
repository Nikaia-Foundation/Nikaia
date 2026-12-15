### Benchmarks Game and json: Nikaia vs. the fastest Rust, C and C++ entries

Counted on 2026-12-15 at commit `6717ca05d` with Nikaia 0.0.1781 and rustc 1.100.1: each program's instructions with overflow checks off, at `x86-64-v3`, divided by those of the Rust entry. A safe program has no `unsafe` in its own source and keeps every check the compiler cannot prove (ADR-prover-checks-v2 D11); an unsafe one may use `unsafe`, such as an `assume` a check is dropped on. The safe row divides by the fastest Rust entry with no `unsafe`, the unsafe row by the fastest entry. The last two columns divide by the fastest C (gcc) and C++ (g++) entry that needs no library, in both rows.

<table class="bench">
<thead><tr><th>problem</th><th>row</th><th>Nikaia program</th><th class="num">tokens</th><th class="num">unsafe</th><th class="num">Rust program</th><th class="num">tokens</th><th class="num">unsafe</th><th class="num">Nikaia vs. Rust</th><th class="num">Nikaia vs. C</th><th class="num">Nikaia vs. C++</th></tr></thead>
<tbody>
<tr><td>n-body</td><td>safe</td><td>speed.nika</td><td class="num">1164</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1211</td><td class="num">0</td><td class="num bench-win">0.50</td><td class="num bench-loss">1.12</td><td class="num bench-loss">1.09</td></tr>
<tr><td>n-body</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">1164</td><td class="num">0</td><td>fastest entry</td><td class="num">1768</td><td class="num">5</td><td class="num bench-loss">1.03</td><td class="num bench-loss">1.12</td><td class="num bench-loss">1.09</td></tr>
<tr><td>spectral-norm</td><td>safe</td><td>speed.nika</td><td class="num">792</td><td class="num">0</td><td>fastest safe entry</td><td class="num">974</td><td class="num">0</td><td class="num bench-win">0.52</td><td class="num bench-win">0.60</td><td class="num bench-win">0.91</td></tr>
<tr><td>spectral-norm</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">792</td><td class="num">0</td><td>fastest entry</td><td class="num">1012</td><td class="num">7</td><td class="num bench-win">0.85</td><td class="num bench-win">0.60</td><td class="num bench-win">0.91</td></tr>
<tr><td>fannkuch-redux</td><td>safe</td><td>speed.nika</td><td class="num">968</td><td class="num">0</td><td>fastest safe entry</td><td class="num">714</td><td class="num">0</td><td class="num bench-win">0.50</td><td class="num bench-loss">1.42</td><td class="num bench-loss">1.15</td></tr>
<tr><td>fannkuch-redux</td><td>unsafe</td><td>speed-unsafe.nika</td><td class="num">2124</td><td class="num">1</td><td>fastest entry</td><td class="num">954</td><td class="num">4</td><td class="num bench-loss">1.02</td><td class="num bench-even">0.99</td><td class="num bench-win">0.80</td></tr>
<tr><td>binary-trees</td><td>safe</td><td>speed.nika</td><td class="num">237</td><td class="num">0</td><td>fastest safe entry</td><td class="num">502</td><td class="num">0</td><td class="num bench-loss">1.04</td><td class="num bench-win">0.18</td><td class="num bench-win">0.91</td></tr>
<tr><td>binary-trees</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">237</td><td class="num">0</td><td>fastest entry</td><td class="num">502</td><td class="num">0</td><td class="num bench-loss">1.04</td><td class="num bench-win">0.18</td><td class="num bench-win">0.91</td></tr>
<tr><td>fasta</td><td>safe</td><td>speed.nika</td><td class="num">773</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1487</td><td class="num">0</td><td class="num bench-win">0.51</td><td class="num bench-loss">1.72</td><td class="num bench-win">0.33</td></tr>
<tr><td>fasta</td><td>unsafe</td><td>speed-unsafe.nika</td><td class="num">790</td><td class="num">1</td><td>fastest entry</td><td class="num">1895</td><td class="num">1</td><td class="num bench-win">0.66</td><td class="num bench-loss">1.44</td><td class="num bench-win">0.28</td></tr>
<tr><td>k-nucleotide</td><td>safe</td><td>speed.nika</td><td class="num">624</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1201</td><td class="num">0</td><td class="num bench-loss">1.02</td><td class="num">none</td><td class="num bench-win">0.48</td></tr>
<tr><td>k-nucleotide</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">624</td><td class="num">0</td><td>fastest entry</td><td class="num">1201</td><td class="num">0</td><td class="num bench-loss">1.02</td><td class="num">none</td><td class="num bench-win">0.48</td></tr>
<tr><td>reverse-complement</td><td>safe</td><td>speed.nika</td><td class="num">1165</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1073</td><td class="num">0</td><td class="num bench-win">0.23</td><td class="num bench-loss">1.07</td><td class="num bench-win">0.92</td></tr>
<tr><td>reverse-complement</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">1165</td><td class="num">0</td><td>fastest entry</td><td class="num">1966</td><td class="num">4</td><td class="num bench-win">0.89</td><td class="num bench-loss">1.07</td><td class="num bench-win">0.92</td></tr>
<tr><td>mandelbrot</td><td>safe</td><td>speed.nika</td><td class="num">462</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1311</td><td class="num">0</td><td class="num bench-loss">1.71</td><td class="num bench-win">0.82</td><td class="num bench-loss">1.76</td></tr>
<tr><td>mandelbrot</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">462</td><td class="num">0</td><td>fastest entry</td><td class="num">1311</td><td class="num">0</td><td class="num bench-loss">1.71</td><td class="num bench-win">0.82</td><td class="num bench-loss">1.76</td></tr>
<tr><td>json-small</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-small</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-loss">1.05</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-large</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-large</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-win">0.58</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-deep</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-deep</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-win">0.47</td><td class="num">none</td><td class="num">none</td></tr>
</tbody>
</table>

### YAML: the yaml package vs. the fastest Rust YAML library

Counted on 2026-12-15 at commit `6717ca05d` with Nikaia 0.0.1781 and rustc 1.100.1 (`benches/yaml/bench.nika -- 1`, the large input 1 MB): millions of instructions and of mispredicted branches, Nikaia with only the overflow checks the compiler proves dropped, the Rust programs at their fastest; the last column is the instructions over those of the fastest Rust program of the row's input, below 1× Nikaia needs fewer.

<table class="bench">
<thead><tr><th>input</th><th>program</th><th>own source uses unsafe</th><th class="num">instructions (M)</th><th class="num">mispredicted (M)</th><th class="num">vs. fastest Rust</th></tr></thead>
<tbody>
<tr><td>small</td><td>yaml::events</td><td>no</td><td class="num">0.6</td><td class="num">0.0</td><td class="num bench-win">0.97</td></tr>
<tr><td>small</td><td>unsafe-libyaml</td><td>yes</td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.10</td></tr>
<tr><td>small</td><td>saphyr-parser</td><td>no</td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::events</td><td>no</td><td class="num">208.3</td><td class="num">1.1</td><td class="num bench-win">0.68</td></tr>
<tr><td>large</td><td>unsafe-libyaml</td><td>yes</td><td class="num">355.6</td><td class="num">2.4</td><td class="num">1.17</td></tr>
<tr><td>large</td><td>saphyr-parser</td><td>no</td><td class="num">304.9</td><td class="num">2.1</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::events</td><td>no</td><td class="num">6.8</td><td class="num">0.0</td><td class="num bench-win">0.76</td></tr>
<tr><td>deep</td><td>unsafe-libyaml</td><td>yes</td><td class="num">20.6</td><td class="num">0.0</td><td class="num">2.29</td></tr>
<tr><td>deep</td><td>saphyr-parser</td><td>no</td><td class="num">9.0</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::events</td><td>no</td><td class="num">9.5</td><td class="num">0.0</td><td class="num bench-win">0.58</td></tr>
<tr><td>scalars</td><td>unsafe-libyaml</td><td>yes</td><td class="num">38.1</td><td class="num">0.0</td><td class="num">2.34</td></tr>
<tr><td>scalars</td><td>saphyr-parser</td><td>no</td><td class="num">16.3</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::events</td><td>no</td><td class="num">4.8</td><td class="num">0.1</td><td class="num bench-win">0.91</td></tr>
<tr><td>suite</td><td>unsafe-libyaml</td><td>yes</td><td class="num">6.5</td><td class="num">0.1</td><td class="num">1.23</td></tr>
<tr><td>suite</td><td>saphyr-parser</td><td>no</td><td class="num">5.3</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>small</td><td>yaml::load</td><td>no</td><td class="num">0.6</td><td class="num">0.0</td><td class="num bench-win">0.95</td></tr>
<tr><td>small</td><td>serde_yaml::Value</td><td>yes</td><td class="num">0.8</td><td class="num">0.0</td><td class="num">1.21</td></tr>
<tr><td>small</td><td>saphyr::Yaml</td><td>no</td><td class="num">0.7</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::load</td><td>no</td><td class="num">312.0</td><td class="num">2.1</td><td class="num bench-win">0.77</td></tr>
<tr><td>large</td><td>serde_yaml::Value</td><td>yes</td><td class="num">579.8</td><td class="num">3.7</td><td class="num">1.43</td></tr>
<tr><td>large</td><td>saphyr::Yaml</td><td>no</td><td class="num">406.4</td><td class="num">3.2</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::load</td><td>no</td><td class="num">8.5</td><td class="num">0.0</td><td class="num bench-win">0.65</td></tr>
<tr><td>deep</td><td>serde_yaml::Value</td><td>yes</td><td class="num">26.0</td><td class="num">0.0</td><td class="num">1.99</td></tr>
<tr><td>deep</td><td>saphyr::Yaml</td><td>no</td><td class="num">13.1</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::load</td><td>no</td><td class="num">9.6</td><td class="num">0.0</td><td class="num bench-win">0.63</td></tr>
<tr><td>scalars</td><td>serde_yaml::Value</td><td>yes</td><td class="num">37.3</td><td class="num">0.0</td><td class="num">2.44</td></tr>
<tr><td>scalars</td><td>saphyr::Yaml</td><td>no</td><td class="num">15.3</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::load</td><td>no</td><td class="num">5.0</td><td class="num">0.1</td><td class="num bench-win">0.85</td></tr>
<tr><td>suite</td><td>serde_yaml::Value</td><td>yes</td><td class="num">8.6</td><td class="num">0.1</td><td class="num">1.47</td></tr>
<tr><td>suite</td><td>saphyr::Yaml</td><td>no</td><td class="num">5.8</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>nikaia_yaml::from_str</td><td>no</td><td class="num">329.6</td><td class="num">2.6</td><td class="num bench-win">0.80</td></tr>
<tr><td>large</td><td>serde_yaml::from_str</td><td>yes</td><td class="num">410.7</td><td class="num">2.7</td><td class="num">1.00</td></tr>
</tbody>
</table>

### Solver: the Nikaia solver vs. z3 and cvc5

Counted on 2026-12-15 at commit `6717ca05d` with Nikaia 0.0.1781 against z3 4.15.4 and cvc5 1.4.2 (`scripts/solver.nika -- compare --instructions --tsv --files tests/solver/sample`, the 50-file sample, callgrind): per SMT-LIB logic the median millions of instructions over the files all three solve, the Nikaia solver's divided by z3's and by cvc5's. The Nikaia solver's own source uses no `unsafe`; z3 and cvc5 are C++, which has no safe subset.

<table class="bench">
<thead><tr><th>logic</th><th class="num">Nikaia (M)</th><th class="num">z3 (M)</th><th class="num">cvc5 (M)</th><th class="num">Nikaia vs. z3</th><th class="num">Nikaia vs. cvc5</th></tr></thead>
<tbody>
<tr><td>QF_LIA</td><td class="num">7.2</td><td class="num">24.4</td><td class="num">50.2</td><td class="num bench-win">0.30</td><td class="num bench-win">0.14</td></tr>
<tr><td>QF_LRA</td><td class="num">1.0</td><td class="num">9.0</td><td class="num">17.5</td><td class="num bench-win">0.11</td><td class="num bench-win">0.06</td></tr>
<tr><td>all</td><td class="num">2.1</td><td class="num">14.2</td><td class="num">18.8</td><td class="num bench-win">0.15</td><td class="num bench-win">0.11</td></tr>
</tbody>
</table>
