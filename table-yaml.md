Counted on 2026-12-14 at commit `85d29bb92` with Nikaia 0.0.1748 and rustc 1.100.1 (`benches/yaml/bench.nika -- 1`, the large input 1 MB): millions of instructions and of mispredicted branches, Nikaia with only the overflow checks the compiler proves dropped, the Rust programs at their fastest; the last column is the instructions over those of the fastest Rust program of the row's input, below 1× Nikaia needs fewer.

<table class="bench">
<thead><tr><th>input</th><th>program</th><th>own source uses unsafe</th><th class="num">instructions (M)</th><th class="num">mispredicted (M)</th><th class="num">vs. fastest Rust</th></tr></thead>
<tbody>
<tr><td>small</td><td>yaml::events</td><td>no</td><td class="num">0.6</td><td class="num">0.0</td><td class="num bench-win">0.97</td></tr>
<tr><td>small</td><td>unsafe-libyaml</td><td>yes</td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.10</td></tr>
<tr><td>small</td><td>saphyr-parser</td><td>no</td><td class="num">0.6</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::events</td><td>no</td><td class="num">216.8</td><td class="num">1.2</td><td class="num bench-win">0.71</td></tr>
<tr><td>large</td><td>unsafe-libyaml</td><td>yes</td><td class="num">355.6</td><td class="num">2.4</td><td class="num">1.17</td></tr>
<tr><td>large</td><td>saphyr-parser</td><td>no</td><td class="num">304.9</td><td class="num">2.1</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::events</td><td>no</td><td class="num">6.9</td><td class="num">0.0</td><td class="num bench-win">0.76</td></tr>
<tr><td>deep</td><td>unsafe-libyaml</td><td>yes</td><td class="num">20.6</td><td class="num">0.0</td><td class="num">2.29</td></tr>
<tr><td>deep</td><td>saphyr-parser</td><td>no</td><td class="num">9.0</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::events</td><td>no</td><td class="num">9.8</td><td class="num">0.0</td><td class="num bench-win">0.60</td></tr>
<tr><td>scalars</td><td>unsafe-libyaml</td><td>yes</td><td class="num">38.1</td><td class="num">0.0</td><td class="num">2.34</td></tr>
<tr><td>scalars</td><td>saphyr-parser</td><td>no</td><td class="num">16.3</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::events</td><td>no</td><td class="num">4.9</td><td class="num">0.1</td><td class="num bench-win">0.93</td></tr>
<tr><td>suite</td><td>unsafe-libyaml</td><td>yes</td><td class="num">6.5</td><td class="num">0.1</td><td class="num">1.24</td></tr>
<tr><td>suite</td><td>saphyr-parser</td><td>no</td><td class="num">5.3</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>small</td><td>yaml::load</td><td>no</td><td class="num">0.7</td><td class="num">0.0</td><td class="num bench-even">1.01</td></tr>
<tr><td>small</td><td>serde_yaml::Value</td><td>yes</td><td class="num">0.8</td><td class="num">0.0</td><td class="num">1.21</td></tr>
<tr><td>small</td><td>saphyr::Yaml</td><td>no</td><td class="num">0.7</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>yaml::load</td><td>no</td><td class="num">365.8</td><td class="num">2.7</td><td class="num bench-win">0.90</td></tr>
<tr><td>large</td><td>serde_yaml::Value</td><td>yes</td><td class="num">579.8</td><td class="num">3.7</td><td class="num">1.43</td></tr>
<tr><td>large</td><td>saphyr::Yaml</td><td>no</td><td class="num">406.4</td><td class="num">3.2</td><td class="num">1.00</td></tr>
<tr><td>deep</td><td>yaml::load</td><td>no</td><td class="num">9.0</td><td class="num">0.0</td><td class="num bench-win">0.69</td></tr>
<tr><td>deep</td><td>serde_yaml::Value</td><td>yes</td><td class="num">26.0</td><td class="num">0.0</td><td class="num">1.99</td></tr>
<tr><td>deep</td><td>saphyr::Yaml</td><td>no</td><td class="num">13.1</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>scalars</td><td>yaml::load</td><td>no</td><td class="num">9.9</td><td class="num">0.0</td><td class="num bench-win">0.65</td></tr>
<tr><td>scalars</td><td>serde_yaml::Value</td><td>yes</td><td class="num">37.3</td><td class="num">0.0</td><td class="num">2.44</td></tr>
<tr><td>scalars</td><td>saphyr::Yaml</td><td>no</td><td class="num">15.3</td><td class="num">0.0</td><td class="num">1.00</td></tr>
<tr><td>suite</td><td>yaml::load</td><td>no</td><td class="num">5.5</td><td class="num">0.1</td><td class="num bench-win">0.94</td></tr>
<tr><td>suite</td><td>serde_yaml::Value</td><td>yes</td><td class="num">8.6</td><td class="num">0.1</td><td class="num">1.47</td></tr>
<tr><td>suite</td><td>saphyr::Yaml</td><td>no</td><td class="num">5.8</td><td class="num">0.1</td><td class="num">1.00</td></tr>
<tr><td>large</td><td>nikaia_yaml::from_str</td><td>no</td><td class="num">337.2</td><td class="num">2.7</td><td class="num bench-win">0.82</td></tr>
<tr><td>large</td><td>serde_yaml::from_str</td><td>yes</td><td class="num">410.7</td><td class="num">2.7</td><td class="num">1.00</td></tr>
</tbody>
</table>
