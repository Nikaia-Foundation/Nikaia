Result: partial: item 1 not built (it cannot meet Done when, measured), item 2 measured as a bound; Done when not reached (std_map brc +1.4 %, 1brc +2.8 %, naive +1.9 % over hashbrown, unchanged)
Files: benches/map/README.md
Commit: benches/map README: a text key's words beside the slot cannot bring brc or naive under hashbrown, measured as a bound
Part: #3913
Body: Measured on d1bbddd4b with measure.nika's method, the table side's std copy changed alone: a compare of only the stored length (same_text returning after n != len) counts brc 296,670,916, 1brc 146,389,984, naive 370,943,516 against hashbrown's 294,800,332 / 149,507,058 / 370,131,301; with no compare at all 290,764,743 / 145,331,761 / 365,282,366; as applied 298,973,999 / 153,698,258 / 377,184,499. Any stored-key compare loads and tests at least as much as the lengths-only one, so words beside the slot (one load less a compared slot than the String's pointer path) cannot bring brc or naive under hashbrown; at most about 1 M of 1brc's 4.2 M. Figures and the reasoning are in benches/map/README.md, last section. No std change.
Tests: no code changed; pre-push green (fmt, adr-refs, version); bounds/asserts of runtime/table.nika on HEAD 23 of 24 indexes, 234 of 234 asserts (unchanged)
Gate: green
Deviation: To build item 1 (a text key of up to 16 bytes kept as words and length beside the slot) not built: the measured bound shows it cannot meet Done when for brc and naive, and it costs every text-keyed map 24 bytes a bucket and a second table layout
Found: none
Needs: supervisor decision: whether #3913 drops item 1 and targets the caller loop's register pressure and the probe's branch layout instead (naive counts 5.7 M more with a lengths-only compare than with none, about one compare a row), or builds item 1 for 1brc's about 1 M alone
Changelog: none
Issue: wrong I7: the issue names the stored key's pointer load and memcmp per compared slot as what is left, but short keys never call memcmp (same_text compares two words) and a compare that loads only the stored length already counts more than hashbrown on brc (+0.6 %) and naive (+0.2 %)
Comment: #3905 measured bound for #3913: removing the short-key compare entirely puts brc/1brc/naive 1.4 %/2.8 %/1.3 % under hashbrown, a lengths-only compare leaves brc +0.6 % and naive +0.2 % over it; the rest of the text-key gap is the caller loop's codegen, not the compare (benches/map/README.md, last section)
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, disk 33G free; target/map-measure 143M is the bench's own work dir, kept)
Reviewed: 9980ab25d7db76879d732311ec66f699c82660070255c869be407462fa10f1ea
Pushed: local aed805a6c0b3f0afc031108f9d7be5239b989819
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-15: accepted; item 1 dropped on the measured bound; the caller loop's register pressure is filed as #3915 (the branch layout waits on the branch-weight decision #3912), #3913 blocked on it.
