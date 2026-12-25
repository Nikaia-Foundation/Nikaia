# #4549: three runs (e1 14:42, e2 15:46, e3 16:48 UTC, 2026-12-21), 41 rounds, this lane's shared 4-core VM, binary $NIKAIA_OLD (537b40b8), game.nika at b24e4347

Per estimate, per mille of the estimate: range = max-min of the three quiet runs (mean over programs / max), spread = mean IQR, busy = move of the disturbed run from the quiet run of the same hour (mean / max). Burst: `taskset -c 1` busy loop (`while :; do :; done`), 1 s on / 2 s off, the whole run. References fixed: fannkuch-redux c, n-body and json-small rust; pairs against rust. pinned-* = single runs pinned to a half (--pinned).

```
a                  55     72     89     35     48
b                  56     90    101     51     73
b-cpu              41     64     82     28     47
c                  66    112     27     36     57
c-cpu              28     49     32     43     90
estimate        range    max spread   busy    max
pinned-a           54    100     79     39     56
pinned-b           42     77     88     35     55
pinned-b-cpu       31     58     82     18     33
pinned-c           34     50     32     23     48
pinned-c-cpu       20     33     24     27     47
together           30     65    101     36     74
together-cpu       36     49    102     28     51

a              fannkuch-redux rust          range   72 spread   87 busy-move   45 | e1=1450(1385) e2=1349(1364) e3=1392(1395)
a              fannkuch-redux speed         range   71 spread   77 busy-move   48 | e1=7200(6852) e2=6705(6672) e3=6808(6648)
a              fannkuch-redux speed-unsafe  range   46 spread   85 busy-move   32 | e1=5711(5569) e2=5455(5399) e3=5560(5380)
a              json-small speed             range   37 spread  127 busy-move   35 | e1=1014(1040) e2=1046(1083) e3=1052(1047)
a              n-body cpp                   range   40 spread   85 busy-move   15 | e1=1023(1022) e2=1000(1002) e3=1041(1025)
a              n-body speed                 range   66 spread   73 busy-move   33 | e1=1031(1035) e2=979(987) e3=1046(1011)
b              fannkuch-redux rust          range   90 spread  106 busy-move   52 | e1=1468(1392) e2=1341(1366) e3=1405(1383)
b              fannkuch-redux speed         range   90 spread   87 busy-move   73 | e1=7236(6763) e2=6612(6605) e3=6956(6449)
b              fannkuch-redux speed-unsafe  range   45 spread  106 busy-move   70 | e1=5820(5517) e2=5566(5240) e3=5706(5305)
b              json-small speed             range   17 spread  129 busy-move   52 | e1=1020(1040) e2=1020(1073) e3=1038(1049)
b              n-body cpp                   range   29 spread   92 busy-move   13 | e1=1020(1026) e2=1008(1021) e3=1038(1036)
b              n-body speed                 range   62 spread   87 busy-move   48 | e1=1035(1035) e2=973(1020) e3=1025(1030)
b-cpu          fannkuch-redux rust          range   57 spread   67 busy-move   31 | e1=1518(1501) e2=1434(1479) e3=1487(1474)
b-cpu          fannkuch-redux speed         range   64 spread   74 busy-move   47 | e1=2276(2244) e2=2135(2186) e3=2200(2096)
b-cpu          fannkuch-redux speed-unsafe  range   29 spread   74 busy-move   15 | e1=1820(1815) e2=1768(1795) e3=1795(1781)
b-cpu          json-small speed             range   18 spread  117 busy-move   29 | e1=1064(1063) e2=1045(1075) e3=1062(1070)
b-cpu          n-body cpp                   range   20 spread   83 busy-move   15 | e1=1021(1023) e2=1008(1023) e3=1028(1043)
b-cpu          n-body speed                 range   56 spread   79 busy-move   33 | e1=1036(1035) e2=980(1012) e3=1018(1025)
c              fannkuch-redux rust          range   94 spread   18 busy-move   34 | e1=1511(1459) e2=1376(1385) e3=1437(1424)
c              fannkuch-redux speed         range  112 spread   33 busy-move   40 | e1=7669(7594) e2=6856(6984) e3=7366(7072)
c              fannkuch-redux speed-unsafe  range   85 spread   43 busy-move   57 | e1=6207(5855) e2=5702(5571) e3=5965(5682)
c              json-small speed             range   54 spread   27 busy-move   32 | e1=1060(1040) e2=1004(972) e3=1024(993)
c              n-body cpp                   range   24 spread   13 busy-move   28 | e1=1003(1031) e2=1012(1030) e3=1027(1036)
c              n-body speed                 range   29 spread   26 busy-move   25 | e1=1067(1040) e2=1036(1019) e3=1040(1034)
c-cpu          fannkuch-redux rust          range   14 spread   36 busy-move   31 | e1=1556(1519) e2=1537(1490) e3=1558(1521)
c-cpu          fannkuch-redux speed         range   36 spread   40 busy-move   34 | e1=2310(2259) e2=2229(2154) e3=2260(2191)
c-cpu          fannkuch-redux speed-unsafe  range   22 spread   43 busy-move   55 | e1=1852(1751) e2=1811(1736) e3=1825(1766)
c-cpu          json-small speed             range   49 spread   34 busy-move   90 | e1=1046(1050) e2=1080(1024) e3=1098(999)
c-cpu          n-body cpp                   range   17 spread   14 busy-move   23 | e1=1009(1032) e2=1016(1017) e3=1026(1027)
c-cpu          n-body speed                 range   28 spread   24 busy-move   23 | e1=1070(1045) e2=1040(1018) e3=1040(1036)
pinned-a       fannkuch-redux rust          range   50 spread   63 busy-move   31 | e1=1434(1389) e2=1377(1349) e3=1364(1377)
pinned-a       fannkuch-redux speed         range  100 spread   54 busy-move   42 | e1=4024(3857) e2=3639(3592) e3=3739(3699)
pinned-a       fannkuch-redux speed-unsafe  range   67 spread   64 busy-move   40 | e1=3248(3117) e2=3037(2995) e3=3121(3077)
pinned-a       json-small speed             range   29 spread  124 busy-move   56 | e1=1040(1059) e2=1014(1071) e3=1044(1053)
pinned-a       n-body cpp                   range   32 spread   88 busy-move   41 | e1=1021(1023) e2=989(1030) e3=1015(1018)
pinned-a       n-body speed                 range   47 spread   82 busy-move   22 | e1=1036(1042) e2=1010(1026) e3=988(1010)
pinned-b       fannkuch-redux rust          range   50 spread   84 busy-move   34 | e1=1438(1419) e2=1402(1414) e3=1368(1414)
pinned-b       fannkuch-redux speed         range   43 spread   86 busy-move   43 | e1=3958(3805) e2=3801(3638) e3=3792(3805)
pinned-b       fannkuch-redux speed-unsafe  range   77 spread   73 busy-move   52 | e1=3265(3094) e2=3022(2961) e3=3104(3138)
pinned-b       json-small speed             range   39 spread  119 busy-move   55 | e1=1055(1063) e2=1015(1065) e3=1047(989)
pinned-b       n-body cpp                   range   14 spread   79 busy-move    6 | e1=1024(1027) e2=1025(1019) e3=1038(1040)
pinned-b       n-body speed                 range   26 spread   89 busy-move   21 | e1=1035(1036) e2=1024(1003) e3=1008(1029)
pinned-b-cpu   fannkuch-redux rust          range   35 spread   82 busy-move   20 | e1=1479(1482) e2=1441(1459) e3=1428(1457)
pinned-b-cpu   fannkuch-redux speed         range   58 spread   79 busy-move   33 | e1=2231(2242) e2=2146(2192) e3=2106(2175)
pinned-b-cpu   fannkuch-redux speed-unsafe  range   42 spread   86 busy-move   31 | e1=1808(1815) e2=1740(1778) e3=1733(1787)
pinned-b-cpu   json-small speed             range   22 spread  100 busy-move   19 | e1=1040(1056) e2=1032(1052) e3=1055(1042)
pinned-b-cpu   n-body cpp                   range   13 spread   69 busy-move    1 | e1=1023(1023) e2=1026(1026) e3=1036(1035)
pinned-b-cpu   n-body speed                 range   17 spread   73 busy-move    6 | e1=1038(1036) e2=1023(1017) e3=1021(1027)
pinned-c       fannkuch-redux rust          range   43 spread   50 busy-move   25 | e1=1442(1414) e2=1501(1538) e3=1506(1468)
pinned-c       fannkuch-redux speed         range   50 spread   55 busy-move    6 | e1=3980(3964) e2=4141(4117) e3=4186(4159)
pinned-c       fannkuch-redux speed-unsafe  range   33 spread   47 busy-move   19 | e1=3243(3183) e2=3319(3352) e3=3353(3357)
pinned-c       json-small speed             range   40 spread    8 busy-move   48 | e1=1049(1066) e2=1056(1053) e3=1015(1064)
pinned-c       n-body cpp                   range   28 spread   15 busy-move   22 | e1=1004(1026) e2=1025(1015) e3=1032(1040)
pinned-c       n-body speed                 range   12 spread   14 busy-move   16 | e1=1035(1019) e2=1047(1030) e3=1044(1044)
pinned-c-cpu   fannkuch-redux rust          range   21 spread   28 busy-move   43 | e1=1496(1431) e2=1506(1509) e3=1528(1508)
pinned-c-cpu   fannkuch-redux speed         range   27 spread   41 busy-move   22 | e1=2212(2210) e2=2272(2234) e3=2246(2295)
pinned-c-cpu   fannkuch-redux speed-unsafe  range   22 spread   38 busy-move   11 | e1=1781(1762) e2=1812(1809) e3=1821(1834)
pinned-c-cpu   json-small speed             range   33 spread   19 busy-move   47 | e1=1031(1079) e2=1026(1019) e3=998(1039)
pinned-c-cpu   n-body cpp                   range   13 spread    9 busy-move   15 | e1=1016(1025) e2=1029(1014) e3=1024(1031)
pinned-c-cpu   n-body speed                 range    6 spread    7 busy-move   24 | e1=1038(1013) e2=1044(1030) e3=1041(1036)
together       fannkuch-redux c/rust        range   23 spread   98 busy-move   74 | e1=699(686) e2=702(731) e3=715(662)
together       fannkuch-redux speed-unsafe/rust range   65 spread  114 busy-move   39 | e1=2274(2185) e2=2212(2194) e3=2130(2125)
together       fannkuch-redux speed/rust    range   43 spread   88 busy-move   45 | e1=2803(2727) e2=2685(2687) e3=2684(2562)
together       json-small speed/rust        range   18 spread  107 busy-move   16 | e1=1000(984) e2=1015(1012) e3=997(1013)
together       n-body cpp/rust              range   15 spread  108 busy-move   19 | e1=1014(1010) e2=999(1018) e3=1013(1019)
together       n-body speed/rust            range   15 spread   90 busy-move   21 | e1=1009(1025) e2=997(1018) e3=1012(1005)
together-cpu   fannkuch-redux c/rust        range   19 spread   75 busy-move   27 | e1=674(672) e2=677(659) e3=687(678)
together-cpu   fannkuch-redux speed-unsafe/rust range   34 spread  102 busy-move   13 | e1=1220(1221) e2=1200(1185) e3=1179(1186)
together-cpu   fannkuch-redux speed/rust    range   46 spread   78 busy-move   10 | e1=1517(1518) e2=1449(1457) e3=1467(1482)
together-cpu   json-small speed/rust        range   49 spread  151 busy-move   51 | e1=1062(1026) e2=1080(1025) e3=1028(1045)
together-cpu   n-body cpp/rust              range   32 spread  119 busy-move   23 | e1=1019(1026) e2=999(1022) e3=1031(1028)
together-cpu   n-body speed/rust            range   36 spread   84 busy-move   42 | e1=1027(1028) e2=991(1033) e3=1020(1007)
```
