# #4549 results: which timing a burst moves least (2026-12-21, at 55235f77)

Machine: this lane's shared VM, 4 cores. `game.nika --time --scope full.tsv --runs 41 --samples F [--together] PROBLEM`,
problems fannkuch-redux (n 10), n-body (1000000), fasta (2500000); programs the nightly's: Nikaia's and the two fastest
other languages of bench-history's full.tsv. Sessions at 16:48, 17:50, 18:51 UTC; in each, a clean pass and a busy
pass (`taskset -c 0 sh -c 'while :; do :; done'` from 2 s to 5 s after each problem's start; a problem takes 4-33 s).
"alone": today's sequential runs on all cores; "together": every run pinned to cores 0-1 or 2-3 (swapped per round),
then the reference and each other program started at once on the two halves.

Per estimate, over the non-reference programs (7 rows; `medians` counted on 10 rows, the 3 reference rows add 0):
IQR = mean interquartile range in thousandths; clean-d = mean (max - min) of the three clean sessions;
busy|d| = mean |busy value - clean median|; busymax = the largest such shift.

| estimate | IQR | clean-d | busy abs shift | busy max |
| :--- | ---: | ---: | ---: | ---: |
| alone (a) medians | 78 | 16 (23 on 7 rows) | 17 (24) | 138 |
| alone (b) rounds | 116 | 20 | 19 | 72 |
| alone (c) fastest | 32 | 121 | 62 | 145 |
| alone (b) rounds, user+system | 91 | 21 | 10 | 23 |
| alone (c) fastest, user+system | 28 | 110 | 51 | 140 |
| together (a) medians | 106 | 31 (44) | 32 (46) | 291 |
| together (b) rounds | 137 | 36 | 39 | 309 |
| together (c) fastest | 31 | 84 | 52 | 153 |
| together (b) rounds, user+system | 114 | 34 | 25 | 222 |
| together (c) fastest, user+system | 32 | 87 | 49 | 189 |
| together pairs | 192 | 52 | 32 | 187 |

Read: the per-round ratio of user+system time on all cores (alone b-cpu) is the one the burst moved least (mean 10,
at most 23 thousandths) and differs least between sessions after (a) and (b) of wall time (21). The fastest runs (c)
have the narrowest IQR but differ most between sessions (110-121): a narrow spread there does not mean a stable
figure. Pinning to half the cores (together) is worse for every estimate, and changes what is measured: fasta's
threaded Rust entry goes from 1.39 to 1.06-1.18 of C in wall time (C single-threaded, Rust losing two cores'
contention) and to 2.0-2.2 in user+system. A wall-time ratio stays the figure a reader expects; on these figures
(b) of wall time (clean-d 20, busy max 72) bends less under a burst than today's (a) (busy max 138).
fannkuch-redux speed against C here is 1.27-1.34 (published 8315 on 2026-12-19, issue's 1275/1419).

Per program (file `target/game-bench/exp/summary.txt`, the samples `target/game-bench/exp/s*.tsv`):

```
## alone fannkuch-redux
program estimate | clean sessions value [IQR] | clean max-min | busy sessions value (shift)
rust medians | 1403 [84] 1411 [149] 1382 [94] | 29 | 1391 [324] (-12) 1375 [452] (-28) 1265 [400] (-138)
rust rounds | 1401 [152] 1390 [181] 1367 [101] | 34 | 1439 [148] (49) 1368 [147] (-22) 1366 [86] (-24)
rust fastest | 1477 [68] 1433 [32] 1475 [34] | 44 | 1459 [58] (-16) 1368 [49] (-107) 1489 [62] (14)
rust rounds-cpu | 1481 [139] 1458 [121] 1436 [97] | 45 | 1478 [106] (20) 1444 [110] (-14) 1453 [77] (-5)
rust fastest-cpu | 1536 [8] 1515 [29] 1529 [40] | 21 | 1480 [14] (-49) 1487 [41] (-42) 1530 [16] (1)
c medians | 1000 [96] 1000 [97] 1000 [85] | 0 | 1000 [210] (0) 1000 [303] (0) 1000 [264] (0)
c rounds | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c fastest | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c rounds-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c fastest-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
speed medians | 1323 [127] 1310 [93] 1338 [138] | 28 | 1318 [246] (-5) 1277 [347] (-46) 1271 [392] (-52)
speed rounds | 1324 [169] 1303 [185] 1301 [123] | 23 | 1306 [164] (3) 1273 [145] (-30) 1336 [130] (33)
speed fastest | 1392 [50] 1265 [34] 1349 [40] | 127 | 1398 [64] (49) 1245 [35] (-104) 1388 [15] (39)
speed rounds-cpu | 1222 [78] 1210 [167] 1180 [65] | 42 | 1199 [80] (-11) 1195 [93] (-15) 1208 [84] (-2)
speed fastest-cpu | 1230 [6] 1146 [5] 1229 [32] | 84 | 1199 [13] (-30) 1194 [22] (-35) 1204 [13] (-25)
## alone n-body
program estimate | clean sessions value [IQR] | clean max-min | busy sessions value (shift)
rust medians | 1000 [73] 1000 [49] 1000 [76] | 0 | 1000 [55] (0) 1000 [48] (0) 1000 [134] (0)
rust rounds | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
rust fastest | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
rust rounds-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
rust fastest-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
cpp medians | 1014 [80] 1002 [92] 1020 [88] | 18 | 1013 [47] (-1) 1017 [81] (3) 1046 [131] (32)
cpp rounds | 1024 [88] 1001 [91] 1021 [120] | 23 | 1021 [79] (0) 1032 [93] (11) 1047 [102] (26)
cpp fastest | 1029 [18] 941 [8] 1034 [18] | 93 | 1044 [7] (15) 984 [16] (-45) 1091 [12] (62)
cpp rounds-cpu | 1022 [71] 1011 [72] 1017 [110] | 11 | 1019 [48] (2) 1030 [64] (13) 1029 [93] (12)
cpp fastest-cpu | 1029 [4] 946 [14] 1030 [42] | 84 | 1040 [7] (11) 984 [32] (-45) 1091 [7] (62)
speed medians | 1012 [43] 1013 [64] 1025 [72] | 13 | 1019 [44] (6) 1039 [55] (26) 1002 [52] (-11)
speed rounds | 1019 [72] 1016 [100] 1024 [71] | 8 | 1005 [79] (-14) 1042 [57] (23) 993 [145] (-26)
speed fastest | 1027 [10] 950 [64] 1043 [26] | 93 | 1140 [10] (113) 999 [19] (-28) 1045 [27] (18)
speed rounds-cpu | 1021 [46] 1018 [71] 1029 [71] | 11 | 1016 [70] (-5) 1040 [46] (19) 1002 [118] (-19)
speed fastest-cpu | 1029 [4] 946 [66] 1046 [21] | 100 | 1133 [17] (104) 996 [23] (-33) 1048 [46] (19)
## alone fasta
program estimate | clean sessions value [IQR] | clean max-min | busy sessions value (shift)
rust medians | 1393 [107] 1420 [113] 1427 [78] | 34 | 1405 [137] (-15) 1462 [296] (42) 1400 [89] (-20)
rust rounds | 1416 [176] 1415 [204] 1418 [78] | 3 | 1416 [227] (0) 1488 [396] (72) 1411 [263] (-5)
rust fastest | 1503 [12] 1393 [13] 1741 [124] | 348 | 1390 [6] (-113) 1600 [15] (97) 1462 [61] (-41)
rust rounds-cpu | 1415 [151] 1425 [187] 1423 [93] | 10 | 1403 [79] (-20) 1428 [253] (5) 1400 [110] (-23)
rust fastest-cpu | 1501 [10] 1380 [29] 1694 [130] | 314 | 1390 [2] (-111) 1583 [6] (82) 1470 [50] (-31)
c medians | 1000 [43] 1000 [58] 1000 [28] | 0 | 1000 [41] (0) 1000 [37] (0) 1000 [101] (0)
c rounds | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c fastest | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c rounds-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c fastest-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
speed medians | 1226 [42] 1220 [73] 1240 [43] | 20 | 1229 [41] (3) 1255 [67] (29) 1243 [41] (17)
speed rounds | 1233 [80] 1221 [99] 1240 [94] | 19 | 1231 [76] (-2) 1256 [113] (23) 1249 [170] (16)
speed fastest | 1290 [14] 1218 [22] 1243 [6] | 72 | 1358 [6] (115) 1293 [8] (50) 1245 [95] (2)
speed rounds-cpu | 1242 [73] 1222 [44] 1245 [76] | 23 | 1240 [32] (-2) 1254 [120] (12) 1251 [156] (9)
speed fastest-cpu | 1314 [4] 1223 [33] 1251 [12] | 91 | 1343 [2] (92) 1311 [12] (60) 1265 [123] (14)
speed-unsafe medians | 1217 [61] 1237 [33] 1239 [52] | 22 | 1219 [40] (-18) 1232 [84] (-5) 1237 [44] (0)
speed-unsafe rounds | 1232 [85] 1207 [100] 1235 [76] | 28 | 1228 [58] (-4) 1234 [84] (2) 1246 [72] (14)
speed-unsafe fastest | 1229 [5] 1223 [14] 1294 [61] | 71 | 1297 [8] (68) 1374 [13] (145) 1289 [92] (60)
speed-unsafe rounds-cpu | 1236 [78] 1240 [55] 1242 [47] | 6 | 1237 [32] (-3) 1237 [46] (-3) 1244 [70] (4)
speed-unsafe fastest-cpu | 1253 [33] 1219 [11] 1296 [55] | 77 | 1289 [3] (36) 1393 [16] (140) 1303 [96] (50)
## together fannkuch-redux
program estimate | clean sessions value [IQR] | clean max-min | busy sessions value (shift)
rust medians | 1392 [244] 1459 [98] 1409 [222] | 67 | 1476 [525] (67) 1363 [395] (-46) 1395 [400] (-14)
rust rounds | 1412 [198] 1472 [208] 1406 [181] | 66 | 1494 [248] (82) 1420 [241] (8) 1423 [179] (11)
rust fastest | 1460 [12] 1459 [75] 1393 [32] | 67 | 1509 [15] (50) 1402 [23] (-57) 1468 [24] (9)
rust rounds-cpu | 1422 [117] 1492 [132] 1433 [180] | 70 | 1467 [116] (34) 1452 [144] (19) 1437 [100] (4)
rust fastest-cpu | 1513 [54] 1513 [58] 1423 [21] | 90 | 1519 [25] (6) 1492 [33] (-21) 1534 [31] (21)
rust together | 1417 [164] 1380 [171] 1370 [234] | 47 | 1423 [151] (43) 1375 [191] (-5) 1372 [167] (-8)
c medians | 1000 [79] 1000 [124] 1000 [152] | 0 | 1000 [152] (0) 1000 [148] (0) 1000 [133] (0)
c rounds | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c fastest | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c rounds-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c fastest-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c together | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
speed medians | 1277 [138] 1211 [181] 1261 [168] | 66 | 1252 [348] (-9) 1198 [457] (-63) 1169 [391] (-92)
speed rounds | 1258 [158] 1235 [218] 1217 [152] | 41 | 1286 [236] (51) 1234 [209] (-1) 1204 [151] (-31)
speed fastest | 1249 [69] 1238 [79] 1189 [33] | 60 | 1272 [24] (34) 1235 [57] (-3) 1251 [25] (13)
speed rounds-cpu | 1191 [81] 1216 [59] 1190 [132] | 26 | 1197 [122] (6) 1181 [110] (-10) 1182 [87] (-9)
speed fastest-cpu | 1206 [27] 1211 [55] 1173 [15] | 38 | 1206 [40] (0) 1214 [26] (8) 1206 [26] (0)
speed together | 1194 [188] 1166 [95] 1168 [301] | 28 | 1150 [136] (-18) 1216 [206] (48) 1145 [185] (-23)
## together n-body
program estimate | clean sessions value [IQR] | clean max-min | busy sessions value (shift)
rust medians | 1000 [74] 1000 [53] 1000 [70] | 0 | 1000 [36] (0) 1000 [112] (0) 1000 [124] (0)
rust rounds | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
rust fastest | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
rust rounds-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
rust fastest-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
rust together | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
cpp medians | 1028 [111] 1028 [64] 1012 [51] | 16 | 1020 [40] (-8) 1058 [116] (30) 1043 [154] (15)
cpp rounds | 1032 [108] 1018 [84] 1015 [67] | 17 | 1014 [72] (-4) 1046 [117] (28) 1040 [88] (22)
cpp fastest | 1046 [18] 1018 [6] 1027 [19] | 28 | 980 [34] (-47) 1045 [13] (18) 874 [5] (-153)
cpp rounds-cpu | 1022 [87] 1021 [51] 1022 [53] | 1 | 1019 [42] (-3) 1049 [123] (27) 1036 [55] (14)
cpp fastest-cpu | 1056 [50] 1010 [6] 1025 [7] | 46 | 1030 [33] (5) 1087 [16] (62) 898 [9] (-127)
cpp together | 1061 [276] 994 [90] 1046 [183] | 67 | 1020 [98] (-26) 1006 [207] (-40) 1048 [170] (2)
speed medians | 1014 [61] 1036 [58] 1009 [58] | 27 | 1030 [47] (16) 1040 [91] (26) 1011 [33] (-3)
speed rounds | 1018 [72] 1029 [79] 1025 [134] | 11 | 1030 [55] (5) 1012 [104] (-13) 1008 [103] (-17)
speed fastest | 1089 [7] 1035 [8] 1185 [25] | 150 | 1010 [5] (-79) 981 [56] (-108) 967 [22] (-122)
speed rounds-cpu | 1019 [69] 1033 [52] 1032 [115] | 14 | 1031 [40] (-1) 1028 [87] (-4) 1015 [103] (-17)
speed fastest-cpu | 1094 [5] 1023 [3] 1148 [18] | 125 | 1066 [3] (-28) 1016 [42] (-78) 969 [11] (-125)
speed together | 1006 [105] 1022 [66] 1003 [73] | 19 | 1014 [71] (8) 984 [165] (-22) 972 [226] (-34)
## together fasta
program estimate | clean sessions value [IQR] | clean max-min | busy sessions value (shift)
rust medians | 1114 [165] 1061 [260] 1176 [299] | 115 | 1405 [711] (291) 1177 [324] (63) 1293 [483] (179)
rust rounds | 1072 [202] 1086 [272] 1173 [273] | 101 | 1395 [799] (309) 1141 [361] (55) 1219 [479] (133)
rust fastest | 1098 [36] 1156 [12] 1132 [34] | 58 | 1045 [118] (-87) 1145 [71] (13) 1177 [117] (45)
rust rounds-cpu | 2071 [215] 2040 [323] 2140 [332] | 100 | 2293 [782] (222) 2086 [345] (15) 2164 [577] (93)
rust fastest-cpu | 2152 [73] 2222 [17] 2197 [86] | 70 | 2008 [96] (-189) 2189 [56] (-8) 2306 [62] (109)
rust together | 1302 [484] 1157 [523] 1192 [405] | 145 | 1190 [303] (-2) 1379 [430] (187) 1301 [530] (109)
c medians | 1000 [40] 1000 [43] 1000 [41] | 0 | 1000 [28] (0) 1000 [68] (0) 1000 [30] (0)
c rounds | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c fastest | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c rounds-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c fastest-cpu | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
c together | 1000 [0] 1000 [0] 1000 [0] | 0 | 1000 [0] (0) 1000 [0] (0) 1000 [0] (0)
speed medians | 1238 [82] 1237 [48] 1249 [47] | 12 | 1242 [32] (4) 1265 [95] (27) 1241 [64] (3)
speed rounds | 1239 [107] 1241 [66] 1239 [63] | 2 | 1231 [60] (-8) 1245 [83] (6) 1245 [45] (6)
speed fastest | 1313 [30] 1283 [5] 1274 [56] | 39 | 1272 [9] (-11) 1288 [18] (5) 1256 [13] (-27)
speed rounds-cpu | 1225 [97] 1248 [32] 1241 [64] | 23 | 1246 [41] (5) 1254 [79] (13) 1250 [71] (9)
speed fastest-cpu | 1330 [34] 1287 [7] 1260 [63] | 70 | 1270 [4] (-17) 1292 [29] (5) 1268 [26] (-19)
speed together | 1218 [108] 1220 [103] 1240 [95] | 22 | 1239 [93] (19) 1252 [127] (32) 1239 [84] (19)
speed-unsafe medians | 1237 [43] 1232 [58] 1232 [63] | 5 | 1235 [35] (3) 1243 [89] (11) 1233 [70] (1)
speed-unsafe rounds | 1236 [91] 1221 [69] 1231 [85] | 15 | 1235 [82] (4) 1249 [96] (18) 1232 [107] (1)
speed-unsafe fastest | 1169 [17] 1352 [7] 1212 [68] | 183 | 1340 [9] (128) 1209 [26] (-3) 1289 [57] (77)
speed-unsafe rounds-cpu | 1235 [91] 1234 [35] 1233 [68] | 2 | 1233 [48] (-1) 1244 [88] (10) 1231 [80] (-3)
speed-unsafe fastest-cpu | 1184 [8] 1357 [2] 1211 [67] | 173 | 1323 [14] (112) 1218 [13] (7) 1303 [30] (92)
speed-unsafe together | 1243 [132] 1230 [76] 1210 [151] | 33 | 1225 [88] (-5) 1226 [158] (-4) 1217 [80] (-13)
```
