### Benchmarks Game and json: Nikaia vs. the fastest Rust, C and C++ entries

Counted on 2026-12-25 at commit `ff9ffcec9` with Nikaia 0.0.1818 and rustc 1.101.0: each program's instructions at `x86-64-v3`, divided by those of the Rust entry. Each side is built as its users build it, linked statically: Nikaia by default, which keeps every check the compiler cannot prove (ADR-prover-checks-v2 D11), Rust by Cargo's release default, which has no overflow checks. A safe program has no `unsafe` in its own source; an unsafe one may use `unsafe`, such as an `assume` a check is dropped on. The safe row divides by the fastest Rust entry with no `unsafe`, the unsafe row by the fastest entry. The last two columns divide by the fastest C (gcc) and C++ (g++) entry that needs no library, in both rows.

<table class="bench">
<thead><tr><th>problem</th><th>row</th><th>Nikaia program</th><th class="num">tokens</th><th class="num">unsafe</th><th class="num">Rust program</th><th class="num">tokens</th><th class="num">unsafe</th><th class="num">Nikaia vs. Rust</th><th class="num">Nikaia vs. C</th><th class="num">Nikaia vs. C++</th></tr></thead>
<tbody>
<tr><td>n-body</td><td>safe</td><td>speed.nika</td><td class="num">1233</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1211</td><td class="num">0</td><td class="num bench-win">0.40</td><td class="num bench-win">0.91</td><td class="num bench-win">0.89</td></tr>
<tr><td>n-body</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">1233</td><td class="num">0</td><td>fastest entry</td><td class="num">1768</td><td class="num">5</td><td class="num bench-win">0.84</td><td class="num bench-win">0.91</td><td class="num bench-win">0.89</td></tr>
<tr><td>spectral-norm</td><td>safe</td><td>speed.nika</td><td class="num">792</td><td class="num">0</td><td>fastest safe entry</td><td class="num">974</td><td class="num">0</td><td class="num bench-even">0.99</td><td class="num bench-loss">1.17</td><td class="num bench-loss">1.58</td></tr>
<tr><td>spectral-norm</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">792</td><td class="num">0</td><td>fastest entry</td><td class="num">1012</td><td class="num">7</td><td class="num bench-loss">1.62</td><td class="num bench-loss">1.17</td><td class="num bench-loss">1.58</td></tr>
<tr><td>fannkuch-redux</td><td>safe</td><td>speed.nika</td><td class="num">1637</td><td class="num">0</td><td>fastest safe entry</td><td class="num">714</td><td class="num">0</td><td class="num bench-win">0.31</td><td class="num bench-win">0.88</td><td class="num bench-win">0.72</td></tr>
<tr><td>fannkuch-redux</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">1637</td><td class="num">0</td><td>fastest entry</td><td class="num">954</td><td class="num">4</td><td class="num bench-win">0.91</td><td class="num bench-win">0.88</td><td class="num bench-win">0.72</td></tr>
<tr><td>binary-trees</td><td>safe</td><td>speed.nika</td><td class="num">237</td><td class="num">0</td><td>fastest safe entry</td><td class="num">502</td><td class="num">0</td><td class="num bench-loss">1.22</td><td class="num bench-win">0.21</td><td class="num bench-loss">1.06</td></tr>
<tr><td>binary-trees</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">237</td><td class="num">0</td><td>fastest entry</td><td class="num">502</td><td class="num">0</td><td class="num bench-loss">1.22</td><td class="num bench-win">0.21</td><td class="num bench-loss">1.06</td></tr>
<tr><td>fasta</td><td>safe</td><td>speed.nika</td><td class="num">773</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1487</td><td class="num">0</td><td class="num bench-win">0.55</td><td class="num bench-loss">1.86</td><td class="num bench-win">0.37</td></tr>
<tr><td>fasta</td><td>unsafe</td><td>speed-unsafe.nika</td><td class="num">790</td><td class="num">1</td><td>fastest entry</td><td class="num">1895</td><td class="num">1</td><td class="num bench-win">0.76</td><td class="num bench-loss">1.65</td><td class="num bench-win">0.33</td></tr>
<tr><td>k-nucleotide</td><td>safe</td><td>speed.nika</td><td class="num">682</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1201</td><td class="num">0</td><td class="num bench-win">0.95</td><td class="num">none</td><td class="num bench-win">0.45</td></tr>
<tr><td>k-nucleotide</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">682</td><td class="num">0</td><td>fastest entry</td><td class="num">1201</td><td class="num">0</td><td class="num bench-win">0.95</td><td class="num">none</td><td class="num bench-win">0.45</td></tr>
<tr><td>reverse-complement</td><td>safe</td><td>speed.nika</td><td class="num">1165</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1073</td><td class="num">0</td><td class="num bench-win">0.24</td><td class="num bench-loss">1.13</td><td class="num bench-win">0.97</td></tr>
<tr><td>reverse-complement</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">1165</td><td class="num">0</td><td>fastest entry</td><td class="num">1966</td><td class="num">4</td><td class="num bench-win">0.94</td><td class="num bench-loss">1.13</td><td class="num bench-win">0.97</td></tr>
<tr><td>mandelbrot</td><td>safe</td><td>speed.nika</td><td class="num">462</td><td class="num">0</td><td>fastest safe entry</td><td class="num">1311</td><td class="num">0</td><td class="num bench-even">1.00</td><td class="num bench-win">0.48</td><td class="num bench-loss">1.03</td></tr>
<tr><td>mandelbrot</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">462</td><td class="num">0</td><td>fastest entry</td><td class="num">1311</td><td class="num">0</td><td class="num bench-even">1.00</td><td class="num bench-win">0.48</td><td class="num bench-loss">1.03</td></tr>
<tr><td>json-small</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-small</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-even">1.01</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-large</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-large</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-win">0.48</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-deep</td><td>safe</td><td>speed.nika</td><td class="num">55</td><td class="num">0</td><td>none: serde_json's own source uses unsafe</td><td class="num"></td><td class="num"></td><td class="num">none</td><td class="num">none</td><td class="num">none</td></tr>
<tr><td>json-deep</td><td>unsafe</td><td>speed.nika, no unsafe needed</td><td class="num">55</td><td class="num">0</td><td>serde_json, its own source uses unsafe</td><td class="num">148</td><td class="num">0</td><td class="num bench-win">0.38</td><td class="num">none</td><td class="num">none</td></tr>
</tbody>
</table>

### YAML: the yaml package vs. the fastest Rust YAML library

Counted on 2026-12-25 at commit `ff9ffcec9` with Nikaia 0.0.1818 and rustc 1.101.0 (`benches/yaml/bench.nika -- 1`, the large input 1 MB): millions of instructions and of mispredicted branches, Nikaia with only the overflow checks the compiler proves dropped, the Rust programs at their fastest; the last column is the instructions over those of the fastest Rust program of the row's input, below 1× Nikaia needs fewer.

<table class="bench">
<thead><tr><th>input</th><th>program</th><th>own source uses unsafe</th><th class="num">instructions (M)</th><th class="num">mispredicted (M)</th><th class="num">vs. fastest Rust</th></tr></thead>
<tbody>
<tr><td>small</td><td>yaml::events</td><td>no</td><td class="num">0.3</td><td class="num">0.0</td><td class="num bench-win">0.88</td></tr>
<tr><td>small</td><td>unsafe-libyaml</td><td>yes</td><td class="num">0.4</td><td class="num">0.0</td><td class="num">1.15</td></tr>
<tr><td>small</td><td>saphyr-parser</td><td>no</td><td class="num">0.4</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::events</td><td>no</td><td class="num">202.5</td><td class="num">1.3</td><td class="num bench-win">0.67</td></tr>
<tr><td>large</td><td>unsafe-libyaml</td><td>yes</td><td class="num">353.9</td><td class="num">2.2</td><td class="num">1.16</td></tr>
<tr><td>large</td><td>saphyr-parser</td><td>no</td><td class="num">303.8</td><td class="num">2.1</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::events</td><td>no</td><td class="num">6.5</td><td class="num">0.0</td><td class="num bench-win">0.74</td></tr>
<tr><td>deep</td><td>unsafe-libyaml</td><td>yes</td><td class="num">20.4</td><td class="num">0.0</td><td class="num">2.32</td></tr>
<tr><td>deep</td><td>saphyr-parser</td><td>no</td><td class="num">8.8</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::events</td><td>no</td><td class="num">9.1</td><td class="num">0.0</td><td class="num bench-win">0.57</td></tr>
<tr><td>scalars</td><td>unsafe-libyaml</td><td>yes</td><td class="num">38.1</td><td class="num">0.0</td><td class="num">2.37</td></tr>
<tr><td>scalars</td><td>saphyr-parser</td><td>no</td><td class="num">16.1</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::events</td><td>no</td><td class="num">4.4</td><td class="num">0.1</td><td class="num bench-win">0.88</td></tr>
<tr><td>suite</td><td>unsafe-libyaml</td><td>yes</td><td class="num">6.3</td><td class="num">0.1</td><td class="num">1.25</td></tr>
<tr><td>suite</td><td>saphyr-parser</td><td>no</td><td class="num">5.0</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>small</td><td>yaml::load</td><td>no</td><td class="num">0.4</td><td class="num">0.0</td><td class="num bench-win">0.85</td></tr>
<tr><td>small</td><td>serde_yaml::Value</td><td>yes</td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.29</td></tr>
<tr><td>small</td><td>saphyr::Yaml</td><td>no</td><td class="num">0.5</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::load</td><td>no</td><td class="num">301.8</td><td class="num">2.0</td><td class="num bench-win">0.74</td></tr>
<tr><td>large</td><td>serde_yaml::Value</td><td>yes</td><td class="num">576.5</td><td class="num">3.8</td><td class="num">1.42</td></tr>
<tr><td>large</td><td>saphyr::Yaml</td><td>no</td><td class="num">405.8</td><td class="num">3.1</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::load</td><td>no</td><td class="num">7.9</td><td class="num">0.0</td><td class="num bench-win">0.61</td></tr>
<tr><td>deep</td><td>serde_yaml::Value</td><td>yes</td><td class="num">25.8</td><td class="num">0.0</td><td class="num">2.00</td></tr>
<tr><td>deep</td><td>saphyr::Yaml</td><td>no</td><td class="num">12.9</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::load</td><td>no</td><td class="num">9.3</td><td class="num">0.0</td><td class="num bench-win">0.61</td></tr>
<tr><td>scalars</td><td>serde_yaml::Value</td><td>yes</td><td class="num">37.1</td><td class="num">0.0</td><td class="num">2.44</td></tr>
<tr><td>scalars</td><td>saphyr::Yaml</td><td>no</td><td class="num">15.2</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::load</td><td>no</td><td class="num">4.5</td><td class="num">0.1</td><td class="num bench-win">0.80</td></tr>
<tr><td>suite</td><td>serde_yaml::Value</td><td>yes</td><td class="num">8.3</td><td class="num">0.1</td><td class="num">1.47</td></tr>
<tr><td>suite</td><td>saphyr::Yaml</td><td>no</td><td class="num">5.6</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>nikaia_yaml::from_str</td><td>no</td><td class="num">322.3</td><td class="num">2.4</td><td class="num bench-win">0.79</td></tr>
<tr><td>large</td><td>serde_yaml::from_str</td><td>yes</td><td class="num">408.1</td><td class="num">2.6</td><td class="num">1.00</td></tr>
</tbody>
</table>

### 1BRC: each Nikaia program vs. the fastest Rust program of its kind

Per row of a run of 1 000 000 rows. Counted on 2026-12-25 at commit `ff9ffcec9` with Nikaia 0.0.1818 and rustc 1.101.0 (`benches/brc/brc.nika -- 1000000 --tsv`): the instructions and mispredicted branches of the whole run divided by its rows, so the start-up cost is in them, at 16 codegen units, at the default CPU level `x86-64` and at `x86-64-v3`; the Nikaia programs on one core, the human-written ones on every core, whose count is the work of all of them. Every Nikaia program is counted as it is built by default: a check the compiler proved is left out, and every other check stays. A safe program has no `unsafe` in its own source; an unsafe one may use it, as `fast-unsafe.nika` does for its `assume`s. Each comparison divides a Nikaia program's instructions by those of its opponent, the fastest Rust program of its kind at the same setting that day. The last table lists every program, without a ratio; in bold, a Nikaia program's figures where it runs fewer instructions than every Rust program at that level.

#### 1BRC: Naive vs. naive

naive.nika vs. naive.rs, the same simple program in both languages.

<table class="bench">
<thead><tr><th>Setting</th><th>Opponent</th><th class="num">naive.nika, instructions per row</th><th class="num">Opponent, instructions per row</th><th class="num">naive.nika vs. naive.rs</th></tr></thead>
<tbody>
<tr><td>1 codegen unit, x86-64</td><td><code>naive.rs</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/naive.rs">code</a><br>by this project</td><td class="num">299.8</td><td class="num">628.3</td><td class="num bench-win">0.48</td></tr>
<tr><td>16 codegen units, x86-64</td><td><code>naive.rs</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/naive.rs">code</a><br>by this project</td><td class="num">296.9</td><td class="num">664.3</td><td class="num bench-win">0.45</td></tr>
<tr><td>16 codegen units, x86-64-v3</td><td><code>naive.rs</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/naive.rs">code</a><br>by this project</td><td class="num">291.0</td><td class="num">654.8</td><td class="num bench-win">0.44</td></tr>
</tbody>
</table>

#### 1BRC: Written as a grammar vs. safe Rust

examples/1brc.nika, whose parser is a grammar block, vs. the fastest Rust program with no unsafe in its source.

<table class="bench">
<thead><tr><th>Setting</th><th>Opponent</th><th class="num">examples/1brc.nika, instructions per row</th><th class="num">Opponent, instructions per row</th><th class="num">examples/1brc.nika vs. fastest safe Rust</th></tr></thead>
<tbody>
<tr><td>1 codegen unit, x86-64</td><td><code>v12_pairs</code> · <a href="https://github.com/sheplu/1brc">code</a><br>by sheplu*</td><td class="num">145.7</td><td class="num">147.0</td><td class="num bench-even">0.99</td></tr>
<tr><td>16 codegen units, x86-64</td><td><code>v12_pairs</code> · <a href="https://github.com/sheplu/1brc">code</a><br>by sheplu*</td><td class="num">151.0</td><td class="num">152.9</td><td class="num bench-even">0.99</td></tr>
<tr><td>16 codegen units, x86-64-v3</td><td><code>v12_pairs</code> · <a href="https://github.com/sheplu/1brc">code</a><br>by sheplu*</td><td class="num">149.0</td><td class="num">139.7</td><td class="num bench-loss">1.07</td></tr>
</tbody>
</table>

#### 1BRC: Safe vs. safe

fast.nika vs. the fastest Rust program with no unsafe in its source.

<table class="bench">
<thead><tr><th>Setting</th><th>Opponent</th><th class="num">fast.nika, instructions per row</th><th class="num">Opponent, instructions per row</th><th class="num">fast.nika vs. fastest safe Rust</th></tr></thead>
<tbody>
<tr><td>1 codegen unit, x86-64</td><td><code>v12_pairs</code> · <a href="https://github.com/sheplu/1brc">code</a><br>by sheplu*</td><td class="num">93.8</td><td class="num">147.0</td><td class="num bench-win">0.64</td></tr>
<tr><td>16 codegen units, x86-64</td><td><code>v12_pairs</code> · <a href="https://github.com/sheplu/1brc">code</a><br>by sheplu*</td><td class="num">93.8</td><td class="num">152.9</td><td class="num bench-win">0.61</td></tr>
<tr><td>16 codegen units, x86-64-v3</td><td><code>v12_pairs</code> · <a href="https://github.com/sheplu/1brc">code</a><br>by sheplu*</td><td class="num">87.8</td><td class="num">139.7</td><td class="num bench-win">0.63</td></tr>
</tbody>
</table>

#### 1BRC: Unsafe vs. unsafe

fast-unsafe.nika vs. the fastest Rust program that uses unsafe. The C++ program `1brc-simd` is shown beside it, not counted as the opponent.

<table class="bench">
<thead><tr><th>Setting</th><th>Opponent</th><th class="num">fast-unsafe.nika, instructions per row</th><th class="num">Opponent, instructions per row</th><th class="num">fast-unsafe.nika vs. fastest unsafe Rust</th><th class="num">1brc-simd (C++), instructions per row</th></tr></thead>
<tbody>
<tr><td>1 codegen unit, x86-64</td><td><code>fast_1brc</code> · <a href="https://github.com/beowolx/fast_1brc">code</a><br>by beowolx</td><td class="num">85.1</td><td class="num">133.9</td><td class="num bench-win">0.64</td><td class="num">does not build</td></tr>
<tr><td>16 codegen units, x86-64</td><td><code>fast_1brc</code> · <a href="https://github.com/beowolx/fast_1brc">code</a><br>by beowolx</td><td class="num">85.1</td><td class="num">130.4</td><td class="num bench-win">0.65</td><td class="num">does not build</td></tr>
<tr><td>16 codegen units, x86-64-v3</td><td><code>fast_1brc</code> · <a href="https://github.com/beowolx/fast_1brc">code</a><br>by beowolx</td><td class="num">77.1</td><td class="num">91.6</td><td class="num bench-win">0.84</td><td class="num">86.5</td></tr>
</tbody>
</table>

#### 1BRC: all programs

Every program of the run, without a ratio.

<table class="bench">
<thead><tr><th>Program</th><th>Style</th><th>Language, mode</th><th>UTF-8 checked</th><th class="num">Instructions, x86-64</th><th class="num">Mispredicted, x86-64</th><th class="num">Instructions, x86-64-v3</th><th class="num">Mispredicted, x86-64-v3</th><th class="num">Tokens</th></tr></thead>
<tbody>
<tr><td><code>examples/1brc.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/examples/1brc.nika">code</a><br>by this project</td><td>normal</td><td>Safe Nikaia</td><td>names, once</td><td class="num">151.0</td><td class="num">0.75</td><td class="num">149.0</td><td class="num">0.76</td><td class="num">656</td></tr>
<tr><td><code>naive.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/naive.nika">code</a><br>by this project</td><td>naive</td><td>Safe Nikaia</td><td>the whole file</td><td class="num">296.9</td><td class="num">3.88</td><td class="num">291.0</td><td class="num">3.91</td><td class="num">375</td></tr>
<tr><td><code>fast.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/fast.nika">code</a><br>by this project</td><td>optimized</td><td>Safe Nikaia</td><td>names, once</td><td class="num"><strong>93.8</strong></td><td class="num"><strong>0.13</strong></td><td class="num"><strong>87.8</strong></td><td class="num"><strong>0.13</strong></td><td class="num">1599</td></tr>
<tr><td><code>fast-unsafe.nika</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/fast-unsafe.nika">code</a><br>by this project</td><td>hack</td><td>Unsafe Nikaia</td><td>names, once</td><td class="num"><strong>85.1</strong></td><td class="num"><strong>0.13</strong></td><td class="num"><strong>77.1</strong></td><td class="num"><strong>0.13</strong></td><td class="num">1966</td></tr>
<tr><td><code>naive.rs</code> · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/naive.rs">code</a><br>by this project</td><td>naive</td><td>Safe Rust</td><td>the whole file</td><td class="num">664.3</td><td class="num">8.68</td><td class="num">654.8</td><td class="num">8.67</td><td class="num">557</td></tr>
<tr><td>AI variant 1 · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/ai1.rs">code</a><br>by an AI assistant, one request</td><td>naive</td><td>Unsafe Rust</td><td>names, once</td><td class="num">289.9</td><td class="num">3.66</td><td class="num">284.1</td><td class="num">3.66</td><td class="num">886</td></tr>
<tr><td>AI variant 2 · <a href="https://github.com/Nikaia-Foundation/Nikaia/blob/main/benches/brc/src/bin/ai2.rs">code</a><br>by an AI assistant, several measured rounds</td><td>optimized</td><td>Unsafe Rust</td><td>names, once</td><td class="num">146.9</td><td class="num">0.35</td><td class="num">132.1</td><td class="num">0.22</td><td class="num">1775</td></tr>
<tr><td><code>fast_1brc</code> · <a href="https://github.com/beowolx/fast_1brc">code</a><br>by beowolx</td><td>hack</td><td>Unsafe Rust</td><td>no</td><td class="num">130.4</td><td class="num">0.49</td><td class="num">91.6</td><td class="num">0.29</td><td class="num">12907</td></tr>
<tr><td><code>v12_pairs</code> · <a href="https://github.com/sheplu/1brc">code</a><br>by sheplu*</td><td>hack</td><td>Safe Rust</td><td>no</td><td class="num">152.9</td><td class="num">0.56</td><td class="num">139.7</td><td class="num">0.56</td><td class="num">at most 17654</td></tr>
<tr><td><code>v20_safe</code> · <a href="https://github.com/automataIA/1brc-rs">code</a><br>by automataIA</td><td>optimized</td><td>Safe Rust</td><td>no</td><td class="num">191.4</td><td class="num">1.68</td><td class="num">188.4</td><td class="num">1.60</td><td class="num">at most 5961</td></tr>
<tr><td><code>v16_flat_table</code> · <a href="https://github.com/automataIA/1brc-rs">code</a><br>by automataIA*</td><td>hack</td><td>Unsafe Rust</td><td>no</td><td class="num">201.6</td><td class="num">0.57</td><td class="num">191.2</td><td class="num">0.57</td><td class="num">at most 3963</td></tr>
<tr><td><code>1brc-simd</code> · <a href="https://github.com/lehuyduc/1brc-simd">code</a><br>by lehuyduc</td><td>hack</td><td>C++</td><td>no</td><td class="num">does not build</td><td class="num">–</td><td class="num">86.5</td><td class="num">0.48</td><td class="num">5412</td></tr>
</tbody>
</table>

Changed by this project, marked `*`: `v12_pairs` is written for aarch64 macOS, and a patch builds its NEON functions on aarch64 only so that it builds on x86-64; `v16_flat_table` is corrected by a patch so that it keeps the 1BRC rules. [`benches/brc/README.md`](https://github.com/Nikaia-Foundation/Nikaia/tree/main/benches/brc) lists both patches.

### VCF: nikaia-vcf vs. bcftools stats and the same algorithm in Rust

Counted on 2026-12-25 at commit `ff9ffcec9` with Nikaia 0.0.1818 and rustc 1.101.0 (`benches/vcf/vcf.nika -- --tsv`): nikaia-vcf, a VCF reader written in Nikaia by Silicon Scaffolding, prints the nine summary counts of `bcftools stats` for a generated GIAB-like VCF of 100 000 records; the same algorithm in plain Rust and `bcftools stats` 1.16 (C, which computes every section of its report) read the same file, and all three print the same nine counts. Millions of instructions and of mispredicted branches of the whole run; nikaia-vcf and the Rust program at `opt-level = 3` with one codegen unit, bcftools with its own flags. Below 1× the program needs fewer instructions than the one of the column.

<table class="bench">
<thead><tr><th>program</th><th class="num">instructions (M)</th><th class="num">mispredicted (M)</th><th class="num">vs. Rust</th><th class="num">vs. bcftools</th></tr></thead>
<tbody>
<tr><td>nikaia-vcf (Nikaia)</td><td class="num">60.4</td><td class="num">0.7</td><td class="num bench-win">0.63</td><td class="num bench-win">0.05</td></tr>
<tr><td>the same algorithm in Rust</td><td class="num">96.1</td><td class="num">1.3</td><td class="num">1.00</td><td class="num">0.09</td></tr>
<tr><td>bcftools stats (C)</td><td class="num">1120.1</td><td class="num">7.9</td><td class="num">11.65</td><td class="num">1.00</td></tr>
</tbody>
</table>

### Solver: the Nikaia solver vs. z3 and cvc5

Counted on 2026-12-25 at commit `ff9ffcec9` with Nikaia 0.0.1818 against z3 4.15.4 and cvc5 1.4.2 (`scripts/solver.nika -- compare --instructions --tsv --files tests/solver/sample`, the 50-file sample, callgrind): per SMT-LIB logic the median millions of instructions over the files all three solve, the Nikaia solver's divided by z3's and by cvc5's. The Nikaia solver's own source uses no `unsafe`; z3 and cvc5 are C++, which has no safe subset.

<table class="bench">
<thead><tr><th>logic</th><th class="num">Nikaia (M)</th><th class="num">z3 (M)</th><th class="num">cvc5 (M)</th><th class="num">Nikaia vs. z3</th><th class="num">Nikaia vs. cvc5</th></tr></thead>
<tbody>
<tr><td>QF_LIA</td><td class="num">6.3</td><td class="num">24.4</td><td class="num">50.2</td><td class="num bench-win">0.26</td><td class="num bench-win">0.13</td></tr>
<tr><td>QF_LRA</td><td class="num">0.8</td><td class="num">9.0</td><td class="num">17.5</td><td class="num bench-win">0.09</td><td class="num bench-win">0.05</td></tr>
<tr><td>all</td><td class="num">1.9</td><td class="num">14.2</td><td class="num">18.8</td><td class="num bench-win">0.14</td><td class="num bench-win">0.10</td></tr>
</tbody>
</table>
