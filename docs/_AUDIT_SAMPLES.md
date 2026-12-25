# Phira / Phigros Chart Sample Audit

Factual compatibility report over 18 sample chart containers (`.pez` ZIP archives and `.zip` archives) from the `Desultory` working directory. No original files were modified; every archive was read in-memory with Python's `zipfile` (no extraction to disk).

Source scope:

- top-level `DesultorySignals.technoplanet-AT.pez`
- `resource/*.pez` (12 charts)
- `output/*.zip` and `output/*.pez` (5 containers)

## Headline findings

| Finding | Value |
| --- | --- |
| Container type | All 18 files are standard **ZIP** archives (all `.pez` and the 2 `.zip` files). Verified by Python `zipfile` opening every file. |
| `info.yml` | **Absent in every file.** No chart carries `info.yml`. All metadata lives in a plain-text `info.txt`. |
| Chart JSON format | **16 Official/Phigros** (`formatVersion: 3`) + **2 RPE** (`EXOPLANETARY MIRAGE`, `Introduction (Desultory Signals)`). |
| Official format detection | Official charts have top-level `formatVersion`, `offset`, `judgeLineList`, and (usually) `blockAreaList`; notes are in `notesAbove` / `notesBelow` with integer `time` (ms) and events are `judgeLineMoveEvents` / `judgeLineRotateEvents` / `judgeLineDisappearEvents` / `speedEvents`. |
| RPE format detection | RPE charts have top-level `META` + `BPMList` + `judgeLineGroup` + `multiLineString` + `multiScale` + `xybind`; notes are a `notes[]` array under each judge line, with `[b,m,s]` triples in `startTime` / `endTime`. |
| `blockAreaList` | Present in **11** charts, absent in **7**. |
| `extra.json` | Present in exactly **3** containers: the three `AT21-Anomaly` outputs. Keys are `bpm` + `effects` (no `videos` key anywhere). |
| Music/art assets | `.ogg` audio + `.png` picture in 16 charts; `EXOPLANETARY MIRAGE` uses `.mp3` + `.jpg`; no `unlockVideo` in any `info.txt`. |

### Note type mapping (per format)

Raw `type` values are format-dependent; the two formats disagree, which is a common source of editor bugs.

- **Official/Phigros**: `1 = Tap`, `2 = Drag`, `3 = Hold`, `4 = Flick`.
- **RPE**: `1 = Tap`, `2 = Hold`, `3 = Flick`, `4 = Drag`.

Sources: [Phigros chart format (Luogu)](https://www.luogu.me/article/4n3sygps), [RPE Note docs](https://teamflos.github.io/phira-docs/print.html), [PhiKotSim multi-format note mapping](https://github.com/OranPie/PhiKotSim).

## Aggregate summary

| File | Format | `info.yml` | `blockAreaList` | `extra.json` | Judge lines | Notes | BPM |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DesultorySignals.technoplanet-AT.pez | Official (v3) | no | **yes (160)** | no | 24 | 2026 | 202.0 |
| resource/DesultorySignals.technoplanet-AT21-2027.pez | Official (v3) | no | **yes (36)** | no | 16 | 2027 | 202.0 |
| resource/今年も「雪降り、メリクリ」目指して頑張ります！！-SP.pez | Official (v3) | no | no | no | 24 | 2500 | 234.0 |
| resource/月詠に鳴る.Feryquitousfeat藍月なくる-AT.pez | Official (v3) | no | no | no | 14 | 938 | 180.0 |
| resource/AboutTheUniverse.SOTUIMIssionary-IN.pez | Official (v3) | no | no | no | 24 | 595 | 180.0 |
| resource/ChronosCollapseLaCampanella.SunsetRay-IN.pez | Official (v3) | no | no | no | 23 | 1500 | 180.0 |
| resource/EXOPLANETARY MIRAGE IN Lv.17ï¼_YYSWYS & Tatsnowï¼_.pez | **RPE** | no | no | no | 45 | 2121 | 192.0 (1 entry) |
| resource/Message.くるぶっこちゃん-SP.pez | Official (v3) | no | **yes (15)** | no | 24 | 600 | 220.0 |
| resource/Petrichor.voidMournfinale-AT.pez | Official (v3) | no | **yes (36)** | no | 24 | 1436 | 163.0 |
| resource/RetributionCycleofRedemption.ArdolfvsDaily天利-IN.pez | Official (v3) | no | no | no | 24 | 1502 | 225.0 |
| resource/Rrharil.TeamGrimoire-AT.pez | Official (v3) | no | no | no | 24 | 1300 | 190.0 |
| resource/TrueHomeTrueWorldRework.816ThreeNumbers-IN.pez | Official (v3) | no | **yes (23)** | no | 24 | 1142 | 220.0 |
| resource/ハテ.rNFrums-AT.pez | Official (v3) | no | **yes (14355)** | no | 66 | 1397 | 220.5 |
| output/DesultorySignals.technoplanet-AT21.zip | Official (v3) | no | **yes (581)** | no | 30 | 4096 | 202.0 |
| output/DesultorySignals.technoplanet-AT21-Anomaly.pez | Official (v3) | no | **yes (581)** | **yes** | 30 | 4096 | 202.0 |
| output/DesultorySignals.technoplanet-AT21-Anomaly-v2.pez | Official (v3) | no | **yes (581)** | **yes** | 30 | 4096 | 202.0 |
| output/DesultorySignals.technoplanet-AT21-Anomaly-v3.zip | Official (v3) | no | **yes (581)** | **yes** | 30 | 4096 | 202.0 |
| output/Introduction (Desultory Signals).pez | **RPE** | no | **yes (19)** | no | 51 | 707 | (BPMList 1 entry) |

## Per-file sections

### 1. `DesultorySignals.technoplanet-AT.pez` (top-level)

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 264 |
| `DesultorySignals.technoplanet.json` | 13,096,106 |
| `DesultorySignals.technoplanet.png` | 408,313 |
| `DesultorySignals.technoplanet.ogg` | 4,427,622 |

**`info.txt`** (no `info.yml` exists)

| Field | Value |
| --- | --- |
| Name | Desultory Signals |
| Song | DesultorySignals.technoplanet.ogg |
| Picture | DesultorySignals.technoplanet.png |
| Chart | DesultorySignals.technoplanet.json |
| Level | AT Lv.18.0 |
| Composer | technoplanet |
| Illustrator | 月光大刺剑 |
| Charter | Ceaseless Signal "不息的信号" |

Fields not present (and therefore unknown/unset): `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart`, `previewEnd`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList`, `blockAreaList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | 160 entries; keys: `topRightPercentage`, `bottomLeftPercentage`, `appearTime`, `enableTime`, `disableTime`, `disappearTime`, `isSubtract`, `rotateEvents`, `moveEvents`, `scaleEvents` |
| Judge lines | 24 |
| Notes (total / above / below) | 2026 / (not split here) |
| Note type distribution | Tap 1 = 1033, Drag 2 = 581, Hold 3 = 278, Flick 4 = 134 |
| BPM | 202.0 (single value across lines) |
| Event counts | `speedEvents` 1172, `judgeLineMoveEvents` 76415, `judgeLineRotateEvents` 29757, `judgeLineDisappearEvents` 34791 |
| `easeType` range | min 0, max 13 (unique: 0,1,2,3,4,5,8,10,11,13); 248 events |
| `startTime`/`endTime` types | `float` (142,135 each); `time` types: `int` 2026 + `float` 1088 |
| RPE-only tokens present | none of `META`, `BPMList`, `xybind`, `multiScale`, `judgeLineGroup`, `numOfNotes`, `isFake`, `bezier`, `easingLeft/Right` |
| Anomalies | None. Contains `blockAreaList` (160), a large mask list. |

### 2. `resource/DesultorySignals.technoplanet-AT21-2027.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 297 |
| `DesultorySignals.technoplanet.json` | 8,505,019 |
| `DesultorySignals.technoplanet.png` | 408,313 |
| `DesultorySignals.technoplanet.ogg` | 4,427,622 |
| `README-AT21.txt` | 1,119 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | Desultory Signals |
| Song | DesultorySignals.technoplanet.ogg |
| Picture | DesultorySignals.technoplanet.png |
| Chart | DesultorySignals.technoplanet.json |
| Level | AT Lv.21.0 |
| Composer | technoplanet |
| Illustrator | 月光大刺剑 |
| Charter | Kinetic Iterative Motif Interface "第03.01次迭响 · Pro共鸣" |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList`, `blockAreaList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | 36 entries; same key set as file 1 (`topRightPercentage` … `scaleEvents`) |
| Judge lines | 16 |
| Notes | 2027 |
| Note type distribution | Tap 1 = 1033, Drag 2 = 581, Hold 3 = 230, Flick 4 = 183 |
| BPM | 202.0 |
| Event counts | `speedEvents` 368, `judgeLineMoveEvents` 31680, `judgeLineRotateEvents` 31680, `judgeLineDisappearEvents` 31680 |
| `easeType` range | min 0, max 0 (unique: 0 only); 5268 events |
| `startTime`/`endTime` types | `float` 352 + `int` 95056 (start); `float` 368 + `int` 95040 (end); `time` types: `float` 5527 |
| RPE-only tokens present | none |
| Anomalies | **Extra `README-AT21.txt`** in the archive (not referenced by `info.txt`). Event counts for move/rotate/disappear are equal (31680), suggesting uniform event arrays. `startTime` mixes `int` and `float` (event-time vs. note-time representations). |

### 3. `resource/今年も「雪降り、メリクリ」目指して頑張ります！！-SP.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 393 |
| `雪降りメリクリ.1.json` | 6,429,171 |
| `雪降りメリクリ.1.png` | 334,957 |
| `雪降りメリクリ.1.ogg` | 3,322,374 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | 今年も「雪降り、メリクリ」目指して頑張ります！！ |
| Song | 雪降りメリクリ.1.ogg |
| Picture | 雪降りメリクリ.1.png |
| Chart | 雪降りメリクリ.1.json |
| Level | **SP Lv.?** (unset) |
| Composer | AiSS vs. 华牧狸 w/ 夜轮 ft.結月ゆかり |
| Illustrator | Vios.NoFurry.git |
| Charter | 今年も「NerSANTA」「BarbarianerSLEDGE」と遊ぼう！！\リンコ*198食べ放題// |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **absent** |
| Judge lines | 24 |
| Notes (above/below) | 2500 (2335 / 165) |
| Note type distribution | Tap 1 = 1290, Drag 2 = 812, Hold 3 = 225, Flick 4 = 173 |
| BPM | 234.0 |
| Event counts | `speedEvents` 1110, `judgeLineMoveEvents` 36481, `judgeLineRotateEvents` 31140, `judgeLineDisappearEvents` 2668 |
| `easeType` | **none** (no easing tokens anywhere) |
| `startTime`/`endTime` types | `float` (71,399 each); `time` types: `int` 2500 |
| RPE-only tokens present | none |
| Anomalies | **Level is literally `SP Lv.?`** (unresolved difficulty). No `blockAreaList`, no easing fields. |

### 4. `resource/月詠に鳴る.Feryquitousfeat藍月なくる-AT.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 315 |
| `月詠に鳴る.Feryquitousfeat藍月なくる.json` | 4,022,856 |
| `月詠に鳴る.Feryquitousfeat藍月なくる.png` | 324,633 |
| `月詠に鳴る.Feryquitousfeat藍月なくる.ogg` | 3,822,785 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | 月詠に鳴る |
| Song | 月詠に鳴る.Feryquitousfeat藍月なくる.ogg |
| Picture | 月詠に鳴る.Feryquitousfeat藍月なくる.png |
| Chart | 月詠に鳴る.Feryquitousfeat藍月なくる.json |
| Level | AT Lv.15.7 |
| Composer | Feryquitous feat.藍月なくる |
| Illustrator | SEGA (V17AMax modified) |
| Charter | StupiGGy |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **absent** |
| Judge lines | 14 |
| Notes (above/below) | 938 (909 / 29) |
| Note type distribution | Tap 1 = 518, Drag 2 = 158, Hold 3 = 170, Flick 4 = 92 |
| BPM | 180.0 |
| Event counts | `speedEvents` 132, `judgeLineMoveEvents` 30261, `judgeLineRotateEvents` 5521, `judgeLineDisappearEvents` 8216 |
| `easeType` | none |
| `startTime`/`endTime` types | `float` (44,130 each); `time` types: `int` 938 |
| RPE-only tokens present | none |
| Anomalies | None. Compact chart (14 lines). |

### 5. `resource/AboutTheUniverse.SOTUIMIssionary-IN.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 268 |
| `AboutTheUniverse.SOTUIMIssionary.json` | 9,441,753 |
| `AboutTheUniverse.SOTUIMIssionary.png` | 364,584 |
| `AboutTheUniverse.SOTUIMIssionary.ogg` | 3,153,959 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | About The Universe |
| Song | AboutTheUniverse.SOTUIMIssionary.ogg |
| Picture | AboutTheUniverse.SOTUIMIssionary.png |
| Chart | AboutTheUniverse.SOTUIMIssionary.json |
| Level | IN Lv.14.4 |
| Composer | SOTUI & MIssionary |
| Illustrator | MC大神knife美工刀 |
| Charter | 波硫二象性 |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **absent** |
| Judge lines | 24 |
| Notes (above/below) | 595 (578 / 17) |
| Note type distribution | Tap 1 = 334, Drag 2 = 32, Hold 3 = 185, Flick 4 = 44 |
| BPM | 180.0 |
| Event counts | `speedEvents` 243, `judgeLineMoveEvents` 63299, `judgeLineRotateEvents` 13484, `judgeLineDisappearEvents` 28484 |
| `easeType` | none |
| `startTime`/`endTime` types | `float` (105,510 each); `time` types: `int` 595 |
| RPE-only tokens present | none |
| Anomalies | None. Heavy move/disappear event usage relative to note count. |

### 6. `resource/ChronosCollapseLaCampanella.SunsetRay-IN.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 289 |
| `ChronosCollapseLaCampanella.SunsetRay.json` | 3,051,124 |
| `ChronosCollapseLaCampanella.SunsetRay.png` | 405,732 |
| `ChronosCollapseLaCampanella.SunsetRay.ogg` | 4,603,589 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | Chronos Collapse - La Campanella |
| Song | ChronosCollapseLaCampanella.SunsetRay.ogg |
| Picture | ChronosCollapseLaCampanella.SunsetRay.png |
| Chart | ChronosCollapseLaCampanella.SunsetRay.json |
| Level | IN Lv.16.3 |
| Composer | SunsetRay |
| Illustrator | 老张 |
| Charter | NerSAN vs. 阿爽 『Collapse』 |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **absent** |
| Judge lines | 23 |
| Notes (above/below) | 1500 (1310 / 190) |
| Note type distribution | Tap 1 = 872, Drag 2 = 544, Hold 3 = 12, Flick 4 = 72 |
| BPM | 180.0 |
| Event counts | `speedEvents` 105, `judgeLineMoveEvents` 18072, `judgeLineRotateEvents` 12071, `judgeLineDisappearEvents` 3386 |
| `easeType` | none |
| `startTime`/`endTime` types | `float` (33,634 each); `time` types: `int` 1500 |
| RPE-only tokens present | none |
| Anomalies | None. Only 12 Holds; note-type mix is heavily Tap/Drag. |

### 7. `resource/EXOPLANETARY MIRAGE IN Lv.17ï¼_YYSWYS & Tatsnowï¼_.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `7686739287508294.jpg` | 384,245 |
| `7686739287508294.json` | 7,515,364 |
| `7686739287508294.mp3` | 7,246,378 |
| `info.txt` | 334 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | EXOPLANETARY MIRAGE |
| Path | 7686739287508294 |
| Song | 7686739287508294.mp3 |
| Picture | 7686739287508294.jpg |
| Chart | 7686739287508294.json |
| Level | IN Lv.17 |
| Composer | かめりあ(Camellia) |
| Charter | ?/*Y5#Y=@5SW#Y=*S/T:AT@=S2-/N+O+¥W#=? |
| LastEditTime | 2026_10_9_14_16_30_ |
| Length | 180.244 |
| EditTime | 60326.452 |
| Group | 比赛谱 |

Illustrator: **absent**. Unset `info.yml` fields: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `BPMList`, `META`, `chartTime`, `judgeLineGroup`, `judgeLineList`, `multiLineString`, `multiScale`, `xybind` |
| Format | **RPE** (`META` present, `formatVersion` absent) |
| `META` | `RPEVersion: 170`, `name`, `level: "IN Lv.17"`, `offset: -190`, `duration: 180.244003`, `charter`, `composer`, `illustration: "YS Kamoi Modified"`, `background`, `song`, `id` |
| `BPMList` | **1 entry**: `{ bpm: 192.0, startTime: [0, 0, 1] }` |
| `chartTime` | 60326.452081899995 |
| `judgeLineGroup` | `["Default"]` |
| Judge lines | 45 |
| Notes (RPE `notes[]`) | 2121 |
| Note type distribution (RPE mapping) | Tap 1 = 741, Hold 2 = 331, Flick 3 = 242, Drag 4 = 807 |
| Event counts | `alphaEvents` 3827, `moveXEvents` 3590, `moveYEvents` 3151, `rotateEvents` 2875, `speedEvents` 180, `inclineEvents` 45 |
| `easingType` range | min 0, max **44** (unique 0–44); 13,668 values; `easingLeft` always 0.0, `easingRight` in [0.984965, 1.0] |
| `startTime`/`endTime` types | **`list` (`[b,m,s]` triples)**: 15,790 start / 15,789 end; no `time` key |
| RPE-only tokens present | `xybind`, `multiScale`, `judgeLineGroup`, `numOfNotes`, `isFake`, `visibleTime`, `yOffset`, `bezier`, `bezierPoints`, `easingLeft`, `easingRight`, `posControl`, `sizeControl`, `alphaControl`, `yControl`, `skewControl`, `inclineEvents`, `moveXEvents`, `moveYEvents`, `scaleXEvents`/`scaleYEvents` (intro only) |
| Anomalies | **The only `RPE` chart using `.mp3` + `.jpg` assets and numeric filenames.** Very wide `easingType` (0–44), the broadest in the sample. Uses `startTime`/`endTime` as `[b,m,s]` beat triples, not ms numbers. |

### 8. `resource/Message.くるぶっこちゃん-SP.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 248 |
| `Message.くるぶっこちゃん.json` | 5,050,100 |
| `Message.くるぶっこちゃん.png` | 382,471 |
| `Message.くるぶっこちゃん.ogg` | 4,417,145 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | Message |
| Song | Message.くるぶっこちゃん.ogg |
| Picture | Message.くるぶっこちゃん.png |
| Chart | Message.くるぶっこちゃん.json |
| Level | **SP Lv.?** (unset) |
| Composer | くるぶっこちゃん |
| Illustrator | 神居冰绘 feat. 祈莲 |
| Charter | **(empty)** |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList`, `blockAreaList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **15 entries**; same key set as file 1 |
| Judge lines | 24 |
| Notes | 600 |
| Note type distribution | Tap 1 = 220, Drag 2 = 200, Hold 3 = 108, Flick 4 = 72 |
| BPM | 220.0 |
| Event counts | `speedEvents` 250, `judgeLineMoveEvents` 28278, `judgeLineRotateEvents` 7740, `judgeLineDisappearEvents` 20221 |
| `easeType` range | min 0, max 13 (unique: 0,1,4,5,6,13); 331 events |
| `startTime`/`endTime` types | `float` (56,489 each); `time` types: `int` 600 + `float` 174 |
| RPE-only tokens present | none |
| Anomalies | **Level is `SP Lv.?`** and **Charter is empty**. Mixed `int`/`float` `time`. |

### 9. `resource/Petrichor.voidMournfinale-AT.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 238 |
| `Petrichor.voidMournfinale.json` | 12,115,246 |
| `Petrichor.voidMournfinale.png` | 526,392 |
| `Petrichor.voidMournfinale.ogg` | 4,669,114 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | Petrichor |
| Song | Petrichor.voidMournfinale.ogg |
| Picture | Petrichor.voidMournfinale.png |
| Chart | Petrichor.voidMournfinale.json |
| Level | AT Lv.17.5 |
| Composer | void (Mournfinale) |
| Illustrator | 青鸟 feat. 祈莲 |
| Charter | Return \| Petrichor |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList`, `blockAreaList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **36 entries**; same key set as file 1 |
| Judge lines | 24 |
| Notes | 1436 |
| Note type distribution | Tap 1 = 988, Drag 2 = 163, Hold 3 = 264, Flick 4 = 21 |
| BPM | 163.0 |
| Event counts | `speedEvents` 785, `judgeLineMoveEvents` 81250, `judgeLineRotateEvents` 21408, `judgeLineDisappearEvents` 32147 |
| `easeType` range | min 0, max 14 (unique: 0,1,2,3,4,5,7,11,13,14); 483 events |
| `startTime`/`endTime` types | `float` (135,590 each); `time` types: `int` 1436 + `float` 271 |
| RPE-only tokens present | none |
| Anomalies | None. Large chart JSON (12 MB) with a modest note count. |

### 10. `resource/RetributionCycleofRedemption.ArdolfvsDaily天利-IN.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 388 |
| `RetributionCycleofRedemption.ArdolfvsDaily天利.json` | 14,796,828 |
| `RetributionCycleofRedemption.ArdolfvsDaily天利.png` | 379,206 |
| `RetributionCycleofRedemption.ArdolfvsDaily天利.ogg` | 4,723,826 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | Retribution ~ Cycle of Redemption ~ |
| Song | RetributionCycleofRedemption.ArdolfvsDaily天利.ogg |
| Picture | RetributionCycleofRedemption.ArdolfvsDaily天利.png |
| Chart | RetributionCycleofRedemption.ArdolfvsDaily天利.json |
| Level | IN Lv.16.2 |
| Composer | Ardolf vs. Daily天利 |
| Illustrator | 死と花の大祭司(ʌᴉoƨმᴉϝ);; |
| Charter | Simon_Axis vs. Likey [Respect Ner as "SP∆DE"] |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **absent** |
| Judge lines | 24 |
| Notes (above/below) | 1502 (1501 / 1) |
| Note type distribution | Tap 1 = 637, Drag 2 = 485, Hold 3 = 251, Flick 4 = 129 |
| BPM | 225.0 |
| Event counts | `speedEvents` 237, `judgeLineMoveEvents` 79574, `judgeLineRotateEvents` 35210, `judgeLineDisappearEvents` 56105 |
| `easeType` | none |
| `startTime`/`endTime` types | `float` (171,126 each); `time` types: `int` 1502 |
| RPE-only tokens present | none |
| Anomalies | None. Nearly all notes are above the line (1501/1502). Very large JSON (14.8 MB). |

### 11. `resource/Rrharil.TeamGrimoire-AT.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 226 |
| `Rrharil.TeamGrimoire.json` | 3,224,475 |
| `Rrharil.TeamGrimoire.png` | 369,620 |
| `Rrharil.TeamGrimoire.ogg` | 3,718,863 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | Rrhar'il |
| Song | Rrharil.TeamGrimoire.ogg |
| Picture | Rrharil.TeamGrimoire.png |
| Chart | Rrharil.TeamGrimoire.json |
| Level | AT Lv.17.6 |
| Composer | Team Grimoire |
| Illustrator | 犀牛坨动画工坊 |
| Charter | RWND -p 16493:62786:92551 |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **absent** |
| Judge lines | 24 |
| Notes (above/below) | 1300 (1275 / 25) |
| Note type distribution | Tap 1 = 991, Drag 2 = 44, Hold 3 = 123, Flick 4 = 142 |
| BPM | 190.0 |
| Event counts | `speedEvents` 166, `judgeLineMoveEvents` 20861, `judgeLineRotateEvents` 12112, `judgeLineDisappearEvents` 2009 |
| `easeType` | none |
| `startTime`/`endTime` types | `float` (35,148 each); `time` types: `int` 1300 |
| RPE-only tokens present | none |
| Anomalies | None. Heavily Tap-dominated (991/1300). |

### 12. `resource/TrueHomeTrueWorldRework.816ThreeNumbers-IN.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 281 |
| `TrueHomeTrueWorldRework.816ThreeNumbers.json` | 6,750,794 |
| `TrueHomeTrueWorldRework.816ThreeNumbers.png` | 310,818 |
| `TrueHomeTrueWorldRework.816ThreeNumbers.ogg` | 4,641,384 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | True Home, True World (Rework) |
| Song | TrueHomeTrueWorldRework.816ThreeNumbers.ogg |
| Picture | TrueHomeTrueWorldRework.816ThreeNumbers.png |
| Chart | TrueHomeTrueWorldRework.816ThreeNumbers.json |
| Level | IN Lv.15.8 |
| Composer | 816ThreeNumbers |
| Illustrator | PEZZ |
| Charter | go back to the - |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList`, `blockAreaList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **23 entries**; same key set as file 1 |
| Judge lines | 24 |
| Notes | 1142 |
| Note type distribution | Tap 1 = 566, Drag 2 = 392, Hold 3 = 93, Flick 4 = 91 |
| BPM | 220.0 |
| Event counts | `speedEvents` 272, `judgeLineMoveEvents` 24263, `judgeLineRotateEvents` 12585, `judgeLineDisappearEvents` 44491 |
| `easeType` range | min 0, max 13 (unique: 0,1,2,3,4,5,6,7,8,13); 394 events |
| `startTime`/`endTime` types | `float` (81,611 each); `time` types: `int` 1142 + `float` 208 |
| RPE-only tokens present | none |
| Anomalies | None. |

### 13. `resource/ハテ.rNFrums-AT.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 192 |
| `ハテ.rNFrums.json` | 16,693,252 |
| `ハテ.rNFrums.png` | 324,685 |
| `ハテ.rNFrums.ogg` | 4,474,564 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | ハテ |
| Song | ハテ.rNFrums.ogg |
| Picture | ハテ.rNFrums.png |
| Chart | ハテ.rNFrums.json |
| Level | AT Lv.17.9 |
| Composer | rN \|\| Frums |
| Illustrator | 宙風みけ \|\| rN |
| Charter | the end of ever. |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList`, `blockAreaList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **14,355 entries** — by far the largest in the sample; same key set as file 1 |
| Judge lines | 66 — most judge lines in the sample |
| Notes | 1397 |
| Note type distribution | Tap 1 = 1016, Drag 2 = 234, Hold 3 = 109, Flick 4 = 38 |
| BPM | 220.5 |
| Event counts | `speedEvents` 1533, `judgeLineMoveEvents` 27731, `judgeLineRotateEvents` 11184, `judgeLineDisappearEvents` 23923 |
| `easeType` range | min 0, max 14 (unique: 0,1,2,3,5,13,14); **26,532 events** |
| `startTime`/`endTime` types | `float` (64,371 each); `time` types: `int` 1397 + `float` 85,706 |
| RPE-only tokens present | none |
| Anomalies | **Extremely large `blockAreaList` (14,355) and `easeType` count (26,532)** relative to only 1,397 notes — heavy mask/animation use. |

### 14. `output/DesultorySignals.technoplanet-AT21.zip`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `info.txt` | 263 |
| `DesultorySignals.technoplanet.json` | 2,351,005 |
| `DesultorySignals.technoplanet.png` | 408,313 |
| `DesultorySignals.technoplanet.ogg` | 4,427,622 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | Desultory Signals |
| Song | DesultorySignals.technoplanet.ogg |
| Picture | DesultorySignals.technoplanet.png |
| Chart | DesultorySignals.technoplanet.json |
| Level | AT Lv.21 |
| Composer | technoplanet |
| Illustrator | 月光大刺剑 |
| Charter | Galactic Pulse Train "六星三叠" |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**chart.json**

| Property | Value |
| --- | --- |
| Top-level keys | `formatVersion`, `offset`, `judgeLineList`, `blockAreaList` |
| Format | Official/Phigros, `formatVersion = 3` |
| `offset` | 0.0 |
| `blockAreaList` | **581 entries**; same key set as file 1 |
| Judge lines | 30 |
| Notes | 4096 — the highest note count in the sample |
| Note type distribution | Tap 1 = 2091, Drag 2 = 1551, Hold 3 = 297, Flick 4 = 157 |
| BPM | 202.0 |
| Event counts | `speedEvents` 162, `judgeLineMoveEvents` 5238, `judgeLineRotateEvents` 5238, `judgeLineDisappearEvents` 5238 |
| `easeType` range | min 0, max 0 (unique: 0 only); 581 events |
| `startTime`/`endTime` types | `int` (15,876 each); `time` types: `int` 4096 + `float` 5593 |
| RPE-only tokens present | none |
| Anomalies | None. `.zip` container rather than `.pez`, but a standard chart zip. No `extra.json`; this is the "clean" AT21 build. |

### 15. `output/DesultorySignals.technoplanet-AT21-Anomaly.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `DesultorySignals.technoplanet.json` | 2,351,005 |
| `DesultorySignals.technoplanet.ogg` | 4,427,622 |
| `DesultorySignals.technoplanet.png` | 408,313 |
| `extra.json` | 751,912 |
| `info.txt` | 263 |
| `shaders/afterimage.glsl` | 9,128 |

**`info.txt`** — identical metadata to file 14 (`Level: AT Lv.21`, Charter `Galactic Pulse Train "六星三叠"`). Unset `info.yml` fields as above.

**chart.json** — identical structure to file 14: Official/Phigros `formatVersion 3`, 30 judge lines, 4096 notes (Tap 2091 / Drag 1551 / Hold 297 / Flick 157), `blockAreaList` 581, BPM 202.0, `easeType` only 0.

**`extra.json`**

| Property | Value |
| --- | --- |
| Top-level keys | `bpm`, `effects` (**no `videos` key**) |
| `bpm` | list of 1: `{ "time": [0,0,1], "bpm": 202.0 }` |
| `effects` | list of **1** effect |
| Effect structure | `{ start, end, shader, vars, global }` — `start: [0,0,1]`, `end: [516,0,1]`, `shader: "/shaders/afterimage.glsl"`, `vars: { energy: [ ... ] }`, `global` present |

Anomalies: **`extra.json` present** (the only `extra.json` in the sample's resource set, and the first of the three anomaly builds). Bundles an `afterimage.glsl` shader and an `effects` list with `[b,m,s]` time triples. `extra.json` uses `time` (RPE-style beat triple) rather than the Official chart's ms `time`.

### 16. `output/DesultorySignals.technoplanet-AT21-Anomaly-v2.pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `DesultorySignals.technoplanet.json` | 2,351,005 |
| `DesultorySignals.technoplanet.ogg` | 4,427,622 |
| `DesultorySignals.technoplanet.png` | 408,313 |
| `extra.json` | 921,982 |
| `info.txt` | 263 |
| `shaders/afterimage.glsl` | 35,451 |
| `shaders/isolate.glsl` | 552 |

**`info.txt`** — same as file 14/15.

**chart.json** — identical to file 14/15 (Official/Phigros v3, 30 lines, 4096 notes, `blockAreaList` 581, BPM 202.0).

**`extra.json`**

| Property | Value |
| --- | --- |
| Top-level keys | `bpm`, `effects` (**no `videos` key**) |
| `bpm` | 1 entry: `{ time: [0,0,1], bpm: 202.0 }` |
| `effects` | list of **2** effects |
| Effect structure | `{ start, end, shader, vars, global }` |
| Effect 1 | `start: [219,17,100]`, `end: [298,259,375]`, `shader: "/shaders/isolate.glsl"`, `vars: {}`, `global: false` |
| Effect 2 | `start: [0,0,1]`, `end: [516,0,1]`, `shader: "/shaders/afterimage.glsl"`, `vars: { energy: [...] }`, `global` present |

Anomalies: adds a second shader (`isolate.glsl`, 552 B) and a second effect entry compared with v1. `extra.json` grew from 751,912 → 921,982 bytes.

### 17. `output/DesultorySignals.technoplanet-AT21-Anomaly-v3.zip`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `DesultorySignals.technoplanet.json` | 2,351,005 |
| `DesultorySignals.technoplanet.ogg` | 4,427,622 |
| `DesultorySignals.technoplanet.png` | 408,313 |
| `extra.json` | 921,982 |
| `info.txt` | 263 |
| `shaders/afterimage.glsl` | 35,647 |
| `shaders/isolate.glsl` | 552 |

**`info.txt`** — same as files 14–16.

**chart.json** — identical to files 14–16 (Official/Phigros v3, 30 lines, 4096 notes, `blockAreaList` 581, BPM 202.0).

**`extra.json`** — same structure as v2: `bpm` (1 entry) + `effects` (2 entries: `isolate.glsl` + `afterimage.glsl`), no `videos` key.

Anomalies: **same logical content as v2, delivered as a `.zip` container instead of `.pez`.** `afterimage.glsl` is 35,647 bytes here vs. 35,451 in v2 (minor shader change). This is the third anomaly iteration; the chart JSON itself is byte-identical to v2.

### 18. `output/Introduction (Desultory Signals).pez`

**Container structure**

| Entry | Size (bytes) |
| --- | --- |
| `DesultorySignals.technoplanet.png` | 408,313 |
| `DesultorySignals.technoplanet.ogg` | 4,427,622 |
| `info.txt` | 261 |
| `Introduction.json` | 708,374 |
| `NoiseField/composeActive.glsl` | 1,907 |
| `NoiseField/composeDisabled.glsl` | 1,143 |
| `NoiseField/config.json` | 3,459 |
| `NoiseField/copy.glsl` | 299 |
| `NoiseField/disabled.glsl` | 3,129 |
| `NoiseField/edge.glsl` | 830 |
| `NoiseField/glow.glsl` | 1,054 |
| `NoiseField/glowExtract.glsl` | 171 |
| `NoiseField/main.glsl` | 15,233 |
| `NoiseField/ready.glsl` | 1,603 |
| `NoiseField/touchMask.glsl` | 1,922 |
| `NoiseField/tex/BlockNoise1.png` | 57,939 |
| `NoiseField/tex/FD_Noise.png` | 88,520 |
| `NoiseField/tex/PointNoise.png` | 4,835 |

**`info.txt`**

| Field | Value |
| --- | --- |
| Name | Introduction (Desultory Signals) |
| Song | DesultorySignals.technoplanet.ogg |
| Picture | DesultorySignals.technoplanet.png |
| Chart | Introduction.json |
| Level | EZ Lv.11 |
| Composer | technoplanet |
| Illustrator | 月光大刺剑 |
| Charter | Galactic Pulse Train "六星三叠" |

Unset: `difficulty`, `format`, `music`, `illustration`, `unlockVideo`, `previewStart/End`, `aspectRatio`, `backgroundDim`, `lineLength`, `offset`, `tip`, `tags`, `intro`, `holdPartialCover`.

**`Introduction.json`**

| Property | Value |
| --- | --- |
| Top-level keys | `META`, `BPMList`, `judgeLineList`, `blockAreaList`, `noiseAreaLayers` |
| Format | **RPE** (`META` present, `formatVersion` absent) |
| `META` | `RPEVersion: 140`, `name`, `level: "EZ Lv.11"`, `offset: 0`, `composer`, `charter`, `illustrator`, `song`, `background` |
| `BPMList` | 1 entry: `{ "bpm": 202, "startTime": [0, 0, 960] }` |
| `blockAreaList` | **19 entries**; keys: `bottomLeft`, `topRight`, `appearTime`, `disappearTime`, `activeIntervals`, `moveYEvents`, `scaleYEvents` (18 of 19) |
| `noiseAreaLayers` | **1 entry**; keys: `id`, `skin`, `channel`, `parameters` |
| Judge lines | 51 |
| Notes (RPE `notes[]`) | 707 |
| Note type distribution (RPE mapping) | Tap 1 = 177, Hold 2 = 50, Flick 3 = 72, Drag 4 = 408 |
| Event counts | `moveXEvents` 146, `moveYEvents` 318, `rotateEvents` 342, `alphaEvents` 347, `speedEvents` 97, `scaleXEvents` 51, `scaleYEvents` 51, `textEvents` 26 |
| `easingType` range | min 1, max 1 (unique: 1 only); 5,562 values |
| `startTime`/`endTime` types | **`list` (`[b,m,s]` triples)**: 6,289 start / 6,288 end; no `time` key |
| RPE-only tokens present | `META`, `BPMList`, `judgeLineGroup` (via RPE), `noiseAreaLayers`, `numOfNotes`, `isFake`, `visibleTime`, `yOffset`, `bezier`, `bezierPoints`, `easingLeft`, `easingRight`, `posControl`, `sizeControl`, `alphaControl`, `yControl`, `skewControl`, `scaleXEvents`, `scaleYEvents`, `textEvents` |
| Anomalies | **Second RPE chart in the sample.** Carries a full `NoiseField/` shader + texture subtree (14 entries), not referenced from `info.txt`. RPE `blockAreaList` uses different keys (`bottomLeft`/`topRight`/`activeIntervals`) than Official `blockAreaList`. `textEvents` appear (26) — not present in any other sample. |

## Compatibility notes for the chart editor

- **`info.yml` must not be assumed present.** None of the 18 samples has it; all metadata is `info.txt` with the keys `Name/Song/Picture/Chart/Level/Composer/Illustrator/Charter` (plus `Path`, `LastEditTime`, `Length`, `EditTime`, `Group` only for `EXOPLANETARY MIRAGE`). Any editor expecting `info.yml` will mis-parse these charts.
- **Two metadata fields are unset:** `SP Lv.?` appears for the two SP charts (`今年も「雪降り…」`, `Message`); `Message` also has an **empty Charter**.
- **Dual note-type semantics must be handled per-format** (Official: 1 Tap / 2 Drag / 3 Hold / 4 Flick; RPE: 1 Tap / 2 Hold / 3 Flick / 4 Drag).
- **Time representation differs sharply:** Official charts store note `time` as integer **milliseconds**; RPE charts store `startTime`/`endTime` as `[b,m,s]` **beat triples**. `extra.json` (RPE-style) also uses `[b,m,s]` triples.
- **`blockAreaList` is Official-only** (present in 11 charts, 0 in the RPE `EXOPLANETARY MIRAGE`; `Introduction` is RPE and has its own RPE-style `blockAreaList` with different keys).
- **`extra.json` only exists in the Anomaly builds**, keys `bpm` + `effects`; **no `videos` key** appears in any sample's `extra.json`.
- **`easeType` (Official block-area events) vs `easingType` (RPE events)** are distinct field names; ranges observed: Official `easeType` 0–14, RPE `easingType` 0–44 (`EXOPLANETARY`) and 1 (`Introduction`).
