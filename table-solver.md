Counted on 2026-12-22 at commit `557afb217` with Nikaia 0.0.1800 against z3 4.15.4 and cvc5 1.4.2 (`scripts/solver.nika -- compare --instructions --tsv --files tests/solver/sample`, the 50-file sample, callgrind): per SMT-LIB logic the median millions of instructions over the files all three solve, the Nikaia solver's divided by z3's and by cvc5's. The Nikaia solver's own source uses no `unsafe`; z3 and cvc5 are C++, which has no safe subset.

<table class="bench">
<thead><tr><th>logic</th><th class="num">Nikaia (M)</th><th class="num">z3 (M)</th><th class="num">cvc5 (M)</th><th class="num">Nikaia vs. z3</th><th class="num">Nikaia vs. cvc5</th></tr></thead>
<tbody>
<tr><td>QF_LIA</td><td class="num">6.9</td><td class="num">24.4</td><td class="num">50.2</td><td class="num bench-win">0.28</td><td class="num bench-win">0.14</td></tr>
<tr><td>QF_LRA</td><td class="num">1.0</td><td class="num">9.0</td><td class="num">17.5</td><td class="num bench-win">0.11</td><td class="num bench-win">0.06</td></tr>
<tr><td>all</td><td class="num">2.0</td><td class="num">14.2</td><td class="num">18.8</td><td class="num bench-win">0.14</td><td class="num bench-win">0.11</td></tr>
</tbody>
</table>
