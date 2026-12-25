# 格式规格（实现摘要）

本文件是实现所依据的字段级摘要，详细来源见 `REFERENCE_INDEX.md` 与 `_AUDIT_*.md`。

## RPE

根：`META`, `BPMList`, `judgeLineList`, `blockAreaList`（RPE Next 噪域，与 Official 不同）, `noiseAreaLayers`, `chartTime`, `judgeLineGroup`, `multiLineString`, `multiScale`, `timeTags`, `xybind`。

判定线：`Group`, `Name`, `Texture`, `anchor`, `eventLayers`（可含 null）, `extended`, `father`, `notes`, `isCover`, `zOrder`, `attachUI`, `isGif`, `posControl`, `sizeControl`, `skewControl`, `yControl`, `alphaControl`, `bpmfactor`, `rotateWithFather`。

音符：`type` 1 Tap / 2 Hold / 3 Flick / 4 Drag；`above` 1 正/0 背；`alpha` 0–255；`startTime`/`endTime` 为 `[b,m,s]`；`size` 仅宽度；`speed`；`isFake`；`visibleTime`（秒）；`yOffset`；`hitsound`；`judgeArea`；`tint`/`color`；`tintHitEffects`。

普通事件：`moveXEvents`, `moveYEvents`, `rotateEvents`, `alphaEvents`, `speedEvents`（字段 `bezier`, `bezierPoints`, `easingLeft`, `easingRight`, `easingType`, `linkgroup`, `start`, `startTime`, `end`, `endTime`）。

扩展：`colorEvents`, `scaleXEvents`, `scaleYEvents`, `textEvents`, `gifEvents`, `inclineEvents`, `paintEvents`（历史）。

## Official

根：`formatVersion`（1/3）, `offset`（秒）, `judgeLineList`, `blockAreaList`。
每条线：`bpm`, `notesAbove`, `notesBelow`, `speedEvents`, `judgeLineMoveEvents`, `judgeLineRotateEvents`, `judgeLineDisappearEvents`。
时间：`secondsPerTick = 60/32/bpm`。
音符：`type` 1 Tap / 2 Drag / 3 Hold / 4 Flick；`time`, `holdTime`（tick）；`positionX`（宽度单位 0.05625×宽）；`speed`（Hold 为尾部速度）；`floorPosition`。
Move v1：整数打包，x/880、y/520；v3：`start/end/start2/end2`（减 0.5）。
噪域：`topRightPercentage`, `bottomLeftPercentage`, `appearTime`, `enableTime`, `disableTime`, `disappearTime`, `isSubtract`, `rotateEvents`, `moveEvents`, `scaleEvents`；时间为秒；缓动 0–14 查表。

## PEC

第一行 offset（ms，减 175 或 150）；`bp`；`cv/cp/cd/ca/cm/cr/cf`；`n1–n4` 及 `#`/`&` 后缀行；最多 30 条线；坐标换算见 `FORMAT_CONFLICTS.md #7`。

## extra.json

`bpm`（单值或列表）, `effects[]`（`start`, `end`, `shader`, `global`, `vars`）, `videos[]`（`path`, `time`, `scale`, `alpha`, `dim`）。
内置 shader 参数由源码注释 `// %默认值%` 解析。

## 资源包

`info.yml`（与谱面包不同）+ 9 个必需图片 + 4 个可选音效；默认值见 `Core/src/respack.rs::ResPackInfo::new_default`。
