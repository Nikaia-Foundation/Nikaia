Counted on 2026-12-24 at commit `0f08053df` with Nikaia 0.0.1805 and rustc 1.100.1 (`benches/yaml/bench.nika -- 1`, the large input 1 MB): millions of instructions and of mispredicted branches, Nikaia with only the overflow checks the compiler proves dropped, the Rust programs at their fastest; the last column is the instructions over those of the fastest Rust program of the row's input, below 1× Nikaia needs fewer.

<table class="bench">
<thead><tr><th>input</th><th>program</th><th>own source uses unsafe</th><th class="num">instructions (M)</th><th class="num">mispredicted (M)</th><th class="num">vs. fastest Rust</th></tr></thead>
<tbody>
<tr><td>small</td><td>yaml::events</td><td>no</td><td class="num">0.3</td><td class="num">0.0</td><td class="num bench-win">0.87</td></tr>
<tr><td>small</td><td>unsafe-libyaml</td><td>yes</td><td class="num">0.4</td><td class="num">0.0</td><td class="num">1.15</td></tr>
<tr><td>small</td><td>saphyr-parser</td><td>no</td><td class="num">0.4</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::events</td><td>no</td><td class="num">200.0</td><td class="num">1.1</td><td class="num bench-win">0.66</td></tr>
<tr><td>large</td><td>unsafe-libyaml</td><td>yes</td><td class="num">353.3</td><td class="num">2.3</td><td class="num">1.16</td></tr>
<tr><td>large</td><td>saphyr-parser</td><td>no</td><td class="num">303.9</td><td class="num">2.1</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::events</td><td>no</td><td class="num">6.4</td><td class="num">0.0</td><td class="num bench-win">0.73</td></tr>
<tr><td>deep</td><td>unsafe-libyaml</td><td>yes</td><td class="num">20.4</td><td class="num">0.0</td><td class="num">2.32</td></tr>
<tr><td>deep</td><td>saphyr-parser</td><td>no</td><td class="num">8.8</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::events</td><td>no</td><td class="num">9.1</td><td class="num">0.0</td><td class="num bench-win">0.57</td></tr>
<tr><td>scalars</td><td>unsafe-libyaml</td><td>yes</td><td class="num">37.9</td><td class="num">0.0</td><td class="num">2.35</td></tr>
<tr><td>scalars</td><td>saphyr-parser</td><td>no</td><td class="num">16.1</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::events</td><td>no</td><td class="num">4.3</td><td class="num">0.1</td><td class="num bench-win">0.86</td></tr>
<tr><td>suite</td><td>unsafe-libyaml</td><td>yes</td><td class="num">6.3</td><td class="num">0.1</td><td class="num">1.24</td></tr>
<tr><td>suite</td><td>saphyr-parser</td><td>no</td><td class="num">5.1</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>small</td><td>yaml::load</td><td>no</td><td class="num">0.4</td><td class="num">0.0</td><td class="num bench-win">0.85</td></tr>
<tr><td>small</td><td>serde_yaml::Value</td><td>yes</td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.30</td></tr>
<tr><td>small</td><td>saphyr::Yaml</td><td>no</td><td class="num">0.5</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::load</td><td>no</td><td class="num">301.9</td><td class="num">2.1</td><td class="num bench-win">0.75</td></tr>
<tr><td>large</td><td>serde_yaml::Value</td><td>yes</td><td class="num">576.4</td><td class="num">3.8</td><td class="num">1.42</td></tr>
<tr><td>large</td><td>saphyr::Yaml</td><td>no</td><td class="num">405.1</td><td class="num">3.0</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::load</td><td>no</td><td class="num">7.9</td><td class="num">0.0</td><td class="num bench-win">0.61</td></tr>
<tr><td>deep</td><td>serde_yaml::Value</td><td>yes</td><td class="num">25.8</td><td class="num">0.0</td><td class="num">2.00</td></tr>
<tr><td>deep</td><td>saphyr::Yaml</td><td>no</td><td class="num">12.9</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::load</td><td>no</td><td class="num">9.3</td><td class="num">0.0</td><td class="num bench-win">0.61</td></tr>
<tr><td>scalars</td><td>serde_yaml::Value</td><td>yes</td><td class="num">37.1</td><td class="num">0.0</td><td class="num">2.45</td></tr>
<tr><td>scalars</td><td>saphyr::Yaml</td><td>no</td><td class="num">15.1</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::load</td><td>no</td><td class="num">4.5</td><td class="num">0.1</td><td class="num bench-win">0.80</td></tr>
<tr><td>suite</td><td>serde_yaml::Value</td><td>yes</td><td class="num">8.3</td><td class="num">0.1</td><td class="num">1.48</td></tr>
<tr><td>suite</td><td>saphyr::Yaml</td><td>no</td><td class="num">5.6</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>nikaia_yaml::from_str</td><td>no</td><td class="num">323.0</td><td class="num">2.4</td><td class="num bench-win">0.79</td></tr>
<tr><td>large</td><td>serde_yaml::from_str</td><td>yes</td><td class="num">407.9</td><td class="num">3.0</td><td class="num">1.00</td></tr>
</tbody>
</table>
