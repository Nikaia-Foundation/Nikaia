1. **Was am meisten kostete:** Die Pro-Instruktion-Analyse des Callgrind-Dumps. Ich musste einen eigenen Parser schreiben (relative Adressen, Namen aus `cfn=`), und `measure.nika` schreibt kein `--dump-instr`. Dazu kamen zwei Wartephasen mit Polling (lower-std, Tests).
2. **Was ich nachschlagen musste:** Dass `switch.patch` auf develop nicht mehr passte (veraltete Cargo.lock-Hunk). Dass `tether` hashbrown einbindet. Wie man `--bounds`/`--asserts` einer einzelnen Runtime-Datei ausliest (die Zusammenfassungszeile per grep).
3. **Checks:** Ausgangsmessung (nützlich, bestätigte +6,7 %), elf naive-Experimente direkt an der gepatchten std-Kopie (je ~20 s, der Kern der Arbeit), volle Messung, Programmtests in beiden Einstellungen, `it maps_hashbrown`, Clippy, fmt, pre-push. Verschwendet: `nikaia-std --lib map::` (0 Tests) und die Zusammenlegung der Klassen-Arme (eine Hypothese ohne Beleg).
4. **Eine Änderung, die am meisten gespart hätte:** builder.md sollte für Leistungsarbeit sagen: zuerst am generierten Rust einer std-Kopie (`target/map-measure/<seite>`) experimentieren, erst danach in `.nika` übertragen. Das spart pro Versuch einen `lower-std`-Zyklus.
5. **Was dem Issue fehlte:**
   - `wrong I4a`: hashbrown ist nicht nur für `map.rs` eine Abhängigkeit von `nikaia-std`; `tether` bindet es ein.
   - `wrong I7`: Die Index-zu-Slot-Adresse kostet 0,07 M, nicht ~6 Instruktionen pro Zeile; die Closure wuchs durch die zweite Probe des Einfügens, nicht durch `find_index`.
   - `knowledge: Measuring | measure.nika baut gegen Kopien unter target/map-measure/, deren lowered .rs man für A/B-Versuche direkt editieren kann.`
6. **Fallen für den nächsten Builder:**
   - Fact: Measuring | Callgrind-Dateien mit `--dump-instr=yes` nutzen relative Positionen (`+n`/`-n`), und Funktionsnamen werden auch in `cfn=`-Zeilen definiert; ein Parser muss beides auswerten.
   - Fact: Measuring | Ein Wert, der über die Arme von `with_key!` hinweg lebt (etwa ein Slot-Zeiger, der in jedem Arm gebildet wird), bringt den `memcmp` pro Zeile aus `str::lines()` in naive zurück.
7. **Für den nächsten Builder in diesem Bereich:**
   - Fact: Map table | Kerndateien sind `crates/nikaia-std/src/runtime/table.nika`, `crates/nikaia-std/src/map.rs`, `benches/map/measure.nika` und `benches/map/switch.patch`; letzteres wird jetzt rückwärts angewendet, um die hashbrown-Seite zu bauen.
   - Fact: Map table | `nikaia run benches/map/measure.nika -- naive` dauert ~45 s; ohne Argument laufen alle sieben Workloads in ~8 min.
   - Fact: Map table | Am 2026-12-15 auf bfdf830b zählte der Switch gegen hashbrown: knuc +1,0 %, churn +3,5 %, std_map brc +2,5 %, 1brc +3,3 %, naive +3,7 % (383.854.216 gegen 370.130.479), k-nucleotide +3,3 %, binary-trees 0.
