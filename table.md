Counted on 2026-12-10 at commit `1c791153d` with Nikaia 0.0.1693 and rustc 1.100.1: each program's instructions with overflow checks off, at `x86-64-v3`, divided by those of the Rust entry. A safe program has no `unsafe` in its own source, and the default build drops only the checks the compiler proves (ADR-prover-checks-v1 D11); an unsafe one may use `unsafe`, such as an `assume` a check is dropped on. The safe row divides by the fastest Rust entry with no `unsafe`, the unsafe row by the fastest entry.

<table class="bench">
<thead><tr><th>problem</th><th>row</th><th>Nikaia program</th><th class="num">tokens</th><th class="num">unsafe</th><th class="num">Rust program</th><th class="num">tokens</th><th class="num">unsafe</th><th class="num">Nikaia ÷ Rust</th></tr></thead>
<tbody>
<tr><td>n-body</td><td>safe</td><td>speed.nika</td><td class="num">1164</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1211</td><td class="num">0</td><td class="num bench-win">0.61</td></tr>
<tr><td>n-body</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">1164</td><td class="num">0</td><td>fastest entry</td><td class="num">1768</td><td class="num">5</td><td class="num bench-loss">1.26</td></tr>
<tr><td>spectral-norm</td><td>safe</td><td>speed.nika</td><td class="num">792</td><td class="num">0</td><td>fastest safe entry</td><td class="num">974</td><td class="num">0</td><td class="num bench-win">0.49</td></tr>
<tr><td>spectral-norm</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">792</td><td class="num">0</td><td>fastest entry</td><td class="num">1012</td><td class="num">7</td><td class="num bench-win">0.81</td></tr>
<tr><td>fannkuch-redux</td><td>safe</td><td>speed.nika</td><td class="num">968</td><td class="num">0</td><td>fastest safe entry</td><td class="num">714</td><td class="num">0</td><td class="num bench-win">0.48</td></tr>
<tr><td>fannkuch-redux</td><td>unsafe</td><td>speed-unsafe.nika</td><td class="num">981</td><td class="num">1</td><td>fastest entry</td><td class="num">954</td><td class="num">4</td><td class="num bench-loss">1.23</td></tr>
<tr><td>binary-trees</td><td>safe</td><td>speed.nika</td><td class="num">237</td><td class="num">0</td><td>fastest safe entry</td><td class="num">502</td><td class="num">0</td><td class="num bench-loss">1.76</td></tr>
<tr><td>binary-trees</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">237</td><td class="num">0</td><td>fastest entry</td><td class="num">502</td><td class="num">0</td><td class="num bench-loss">1.76</td></tr>
<tr><td>fasta</td><td>safe</td><td>speed.nika</td><td class="num">773</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1487</td><td class="num">0</td><td class="num bench-win">0.49</td></tr>
<tr><td>fasta</td><td>unsafe</td><td>speed-unsafe.nika</td><td class="num">790</td><td class="num">1</td><td>fastest entry</td><td class="num">1895</td><td class="num">1</td><td class="num bench-win">0.64</td></tr>
<tr><td>k-nucleotide</td><td>safe</td><td>speed.nika</td><td class="num">624</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1201</td><td class="num">0</td><td class="num bench-win">0.98</td></tr>
<tr><td>k-nucleotide</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">624</td><td class="num">0</td><td>fastest entry</td><td class="num">1201</td><td class="num">0</td><td class="num bench-win">0.98</td></tr>
<tr><td>reverse-complement</td><td>safe</td><td>speed.nika</td><td class="num">907</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1073</td><td class="num">0</td><td class="num bench-loss">1.06</td></tr>
<tr><td>reverse-complement</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">907</td><td class="num">0</td><td>fastest entry</td><td class="num">1966</td><td class="num">4</td><td class="num bench-loss">4.17</td></tr>
<tr><td>json-small</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td></tr>
<tr><td>json-small</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-loss">1.14</td></tr>
<tr><td>json-large</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td></tr>
<tr><td>json-large</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-win">0.61</td></tr>
<tr><td>json-deep</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td></tr>
<tr><td>json-deep</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-win">0.50</td></tr>
</tbody>
</table>

The yaml package against the Rust YAML libraries. Counted on 2026-12-10 at commit `1c791153d` with Nikaia 0.0.1693 and rustc 1.100.1 (`benches/yaml/bench.nika -- 1`, the large input 1 MB): millions of instructions and of mispredicted branches, the Rust programs with overflow checks off; the last column is the instructions with checks off over those of the fastest Rust program of the row's input.

<table class="bench">
<thead><tr><th>input</th><th>program</th><th>own source uses unsafe</th><th class="num">instructions (M), checks on</th><th class="num">mispredicted (M), on</th><th class="num">instructions (M), checks off</th><th class="num">mispredicted (M), off</th><th class="num">off / fastest Rust</th></tr></thead>
<tbody>
<tr><td>small</td><td>yaml::events</td><td>no</td><td class="num">0.6</td><td class="num">0.0</td><td class="num">0.6</td><td class="num">0.0</td><td class="num bench-even">1.01</td></tr>
<tr><td>small</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.10</td></tr>
<tr><td>small</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::events</td><td>no</td><td class="num">285.0</td><td class="num">2.0</td><td class="num">233.8</td><td class="num">1.5</td><td class="num bench-win">0.77</td></tr>
<tr><td>large</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">355.6</td><td class="num">2.4</td><td class="num">1.17</td></tr>
<tr><td>large</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">304.9</td><td class="num">2.1</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::events</td><td>no</td><td class="num">8.6</td><td class="num">0.0</td><td class="num">7.3</td><td class="num">0.0</td><td class="num bench-win">0.81</td></tr>
<tr><td>deep</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">20.6</td><td class="num">0.0</td><td class="num">2.29</td></tr>
<tr><td>deep</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">9.0</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::events</td><td>no</td><td class="num">10.4</td><td class="num">0.0</td><td class="num">9.5</td><td class="num">0.0</td><td class="num bench-win">0.58</td></tr>
<tr><td>scalars</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">38.1</td><td class="num">0.0</td><td class="num">2.34</td></tr>
<tr><td>scalars</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">16.3</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::events</td><td>no</td><td class="num">5.8</td><td class="num">0.1</td><td class="num">5.0</td><td class="num">0.1</td><td class="num bench-win">0.95</td></tr>
<tr><td>suite</td><td>unsafe-libyaml</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">6.5</td><td class="num">0.1</td><td class="num">1.23</td></tr>
<tr><td>suite</td><td>saphyr-parser</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">5.3</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>small</td><td>yaml::load</td><td>no</td><td class="num">0.7</td><td class="num">0.0</td><td class="num">0.7</td><td class="num">0.0</td><td class="num bench-loss">1.05</td></tr>
<tr><td>small</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">0.8</td><td class="num">0.0</td><td class="num">1.21</td></tr>
<tr><td>small</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">0.7</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::load</td><td>no</td><td class="num">427.8</td><td class="num">3.4</td><td class="num">397.2</td><td class="num">2.8</td><td class="num bench-win">0.98</td></tr>
<tr><td>large</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">579.8</td><td class="num">3.7</td><td class="num">1.43</td></tr>
<tr><td>large</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">406.4</td><td class="num">3.2</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::load</td><td>no</td><td class="num">10.3</td><td class="num">0.0</td><td class="num">9.6</td><td class="num">0.0</td><td class="num bench-win">0.73</td></tr>
<tr><td>deep</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">26.0</td><td class="num">0.0</td><td class="num">1.99</td></tr>
<tr><td>deep</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">13.1</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::load</td><td>no</td><td class="num">11.7</td><td class="num">0.1</td><td class="num">10.4</td><td class="num">0.1</td><td class="num bench-win">0.68</td></tr>
<tr><td>scalars</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">37.3</td><td class="num">0.0</td><td class="num">2.44</td></tr>
<tr><td>scalars</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">15.3</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::load</td><td>no</td><td class="num">6.4</td><td class="num">0.1</td><td class="num">5.9</td><td class="num">0.1</td><td class="num bench-even">1.01</td></tr>
<tr><td>suite</td><td>serde_yaml::Value</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">8.6</td><td class="num">0.1</td><td class="num">1.47</td></tr>
<tr><td>suite</td><td>saphyr::Yaml</td><td>no</td><td class="num"></td><td class="num"></td><td class="num">5.8</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>nikaia_yaml::from_str</td><td>no</td><td class="num">397.0</td><td class="num">3.4</td><td class="num">363.9</td><td class="num">2.9</td><td class="num bench-win">0.89</td></tr>
<tr><td>large</td><td>serde_yaml::from_str</td><td>yes</td><td class="num"></td><td class="num"></td><td class="num">410.7</td><td class="num">2.7</td><td class="num">1.00</td></tr>
</tbody>
</table>

1BRC, per row of a run of 200 000 rows. Counted on 2026-12-10 at commit `1c791153d` with Nikaia 0.0.1693 and rustc 1.100.1 (`benches/brc/brc.nika -- 200000 --tsv`): the instructions and mispredicted branches of the whole run divided by its rows, so the start-up cost is in them, at 16 codegen units, at the default CPU level `x86-64` and at `x86-64-v3`; the Nikaia programs on one core, the human-written ones on every core, whose count is the work of all of them. `fast.nika` and `examples/1brc.nika` are counted twice: with the checks the compiler proved removed, and with every check kept, the emitted Rust free of `unsafe`. A safe program has no `unsafe` in its own source; an unsafe one may use it. In bold, a Nikaia program's figures where it runs fewer instructions than every Rust program at that level.

<table class="bench">
<thead><tr><th>Program</th><th>Style</th><th>Language, mode</th><th>UTF-8 checked</th><th class="num">Instructions, x86-64</th><th class="num">Mispredicted, x86-64</th><th class="num">Instructions, x86-64-v3</th><th class="num">Mispredicted, x86-64-v3</th><th class="num">Tokens</th></tr></thead>
<tbody>
<tr><td><code>examples/1brc.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/examples/1brc.nika">code</a><br>by this project, proved checks removed</td><td>normal</td><td>Safe Nikaia</td><td>names, once</td><td class="num">159.8</td><td class="num">1.13</td><td class="num">158.5</td><td class="num">1.14</td><td class="num">653</td></tr>
<tr><td><code>examples/1brc.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/examples/1brc.nika">code</a><br>by this project, every check kept</td><td>normal</td><td>Safe Nikaia</td><td>names, once</td><td class="num">162.7</td><td class="num">1.13</td><td class="num">161.5</td><td class="num">1.14</td><td class="num">653</td></tr>
<tr><td><code>naive.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/naive.nika">code</a><br>by this project</td><td>naive</td><td>Safe Nikaia</td><td>the whole file</td><td class="num">366.3</td><td class="num">5.98</td><td class="num">364.5</td><td class="num">5.87</td><td class="num">372</td></tr>
<tr><td><code>fast.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/fast.nika">code</a><br>by this project, proved checks removed</td><td>optimized</td><td>Safe Nikaia</td><td>names, once</td><td class="num"><strong>105.5</strong></td><td class="num"><strong>0.25</strong></td><td class="num"><strong>99.4</strong></td><td class="num"><strong>0.25</strong></td><td class="num">1603</td></tr>
<tr><td><code>fast.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/fast.nika">code</a><br>by this project, every check kept</td><td>optimized</td><td>Safe Nikaia</td><td>names, once</td><td class="num">156.3</td><td class="num">0.24</td><td class="num">149.2</td><td class="num">0.33</td><td class="num">1603</td></tr>
<tr><td><code>fast-unsafe.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/fast-unsafe.nika">code</a><br>by this project</td><td>hack</td><td>Unsafe Nikaia</td><td>names, once</td><td class="num"><strong>97.4</strong></td><td class="num"><strong>0.24</strong></td><td class="num"><strong>89.3</strong></td><td class="num"><strong>0.25</strong></td><td class="num">1981</td></tr>
<tr><td><code>naive.rs</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/naive.rs">code</a><br>by this project</td><td>naive</td><td>Safe Rust</td><td>the whole file</td><td class="num">673.9</td><td class="num">8.98</td><td class="num">667.7</td><td class="num">8.83</td><td class="num">556</td></tr>
<tr><td>AI variant 1 · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/ai1.rs">code</a><br>by an AI assistant, one request</td><td>naive</td><td>Unsafe Rust</td><td>names, once</td><td class="num">298.7</td><td class="num">3.80</td><td class="num">297.9</td><td class="num">3.80</td><td class="num">879</td></tr>
<tr><td>AI variant 2 · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/ai2.rs">code</a><br>by an AI assistant, several measured rounds</td><td>optimized</td><td>Unsafe Rust</td><td>names, once</td><td class="num">157.4</td><td class="num">0.52</td><td class="num">142.6</td><td class="num">0.40</td><td class="num">1775</td></tr>
<tr><td><code>fast_1brc</code> · <a href="https://github.com/beowolx/fast_1brc">code</a><br>by beowolx</td><td>hack</td><td>Unsafe Rust</td><td>no</td><td class="num">139.4</td><td class="num">0.57</td><td class="num">100.3</td><td class="num">0.36</td><td class="num">12907</td></tr>
<tr><td><code>v12_pairs</code> · <a href="https://github.com/sheplu/1brc">code</a><br>by sheplu*</td><td>hack</td><td>Safe Rust</td><td>no</td><td class="num">161.5</td><td class="num">0.68</td><td class="num">149.2</td><td class="num">0.67</td><td class="num">at most 17654</td></tr>
<tr><td><code>v20_safe</code> · <a href="https://github.com/automataIA/1brc-rs">code</a><br>by automataIA</td><td>optimized</td><td>Safe Rust</td><td>no</td><td class="num">204.3</td><td class="num">1.71</td><td class="num">201.1</td><td class="num">1.62</td><td class="num">at most 5961</td></tr>
<tr><td><code>v16_flat_table</code> · <a href="https://github.com/automataIA/1brc-rs">code</a><br>by automataIA*</td><td>hack</td><td>Unsafe Rust</td><td>no</td><td class="num">221.7</td><td class="num">0.75</td><td class="num">210.3</td><td class="num">0.75</td><td class="num">at most 3963</td></tr>
</tbody>
</table>

Changed by this project, marked `*`: `v12_pairs` is written for aarch64 macOS, and a patch builds its NEON functions on aarch64 only so that it builds on x86-64; `v16_flat_table` is corrected by a patch so that it keeps the 1BRC rules. [`benches/brc/README.md`](https://github.com/Nikaia-Foundation/Nikaia/tree/main/benches/brc) lists both patches.

Our solver against z3 and cvc5. Counted on 2026-12-10 at commit `1c791153d` with Nikaia 0.0.1693 against z3 4.15.4 and cvc5 1.4.2 (`scripts/solver.nika -- compare --instructions --tsv --files tests/solver/sample`, the 50-file sample, callgrind): per SMT-LIB logic the median millions of instructions over the files all three solve, ours divided by z3's and by cvc5's, and the files each answered wrongly. Our solver's own source uses no `unsafe`; z3 and cvc5 are C++, which has no safe subset.

<table class="bench">
<thead><tr><th>logic</th><th class="num">ours (M)</th><th class="num">z3 (M)</th><th class="num">cvc5 (M)</th><th class="num">ours ÷ z3</th><th class="num">ours ÷ cvc5</th><th class="num">wrong answers</th></tr></thead>
<tbody>
<tr><td>QF_LIA</td><td class="num">7.2</td><td class="num">24.4</td><td class="num">50.2</td><td class="num bench-win">0.29</td><td class="num bench-win">0.14</td><td>none</td></tr>
<tr><td>QF_LRA</td><td class="num">1.0</td><td class="num">9.0</td><td class="num">17.5</td><td class="num bench-win">0.11</td><td class="num bench-win">0.06</td><td>none</td></tr>
<tr><td>all</td><td class="num">2.1</td><td class="num">14.2</td><td class="num">18.8</td><td class="num bench-win">0.15</td><td class="num bench-win">0.11</td><td>none</td></tr>
</tbody>
</table>
