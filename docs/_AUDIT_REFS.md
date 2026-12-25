# Reference Project Audit — ReChigros & Phi-TKC

Audited: `/home/yanshangxuan/Desultory/ReChigros` (C++20/SDL3/OpenGL Phigros simulator) and
`/home/yanshangxuan/Desultory/Phi-TKC` (Tauri 2 + Vue 3 + Vuetify 3 chart-rendering workbench).

Neither reference project was modified.

## Licenses (reuse implications)

| Project | License | Verification |
| --- | --- | --- |
| **ReChigros** | **GPL-3.0** (full GPLv3 text) | `ReChigros/LICENSE` — "GNU GENERAL PUBLIC LICENSE, Version 3, 29 June 2007"; README §许可 states "源代码以 GPL-3.0 许可证发布". Third-party deps are stated to all be GPL-3.0-compatible. |
| **Phi-TKC** | **GNU GPL v3** | `Phi-TKC/LICENSE` — same GPLv3 text; README §致谢与许可 states "本项目采用 GNU GPL v3". |

- **ReChigros**: GPL-3.0. Reuse is permitted under GPL-3.0 (copyleft), same terms as Phi-TKC-render-lib.
- **Phi-TKC**: GPL-3.0. Reuse permitted under GPL-3.0. README notes its BA/噪域 render style is adapted from
  Phira-Pro (`GPL-3.0-only`). The project explicitly forks Winamin/Phi-TK.
- Both are **copyleft GPL-3.0**, so any reused code must be distributed under GPL-3.0 with source. Phi-TKC's
  README also flags "部分代码由 AI 辅助编写或修改" (some code AI-assisted).

---

# Part 1 — ReChigros (C++/CMake cross-implementation reference)

## 1. Chart formats supported, and where the parser code lives

**Formats (README §谱面格式 / Chart formats):** Official charts (v1, v3), RPE, PEC. There is also a fourth
internal "plain chart schema" parser (editor-written JSON).

**Parser locations:**
- `src/chart/OfficialChartParser.cpp` + `include/rechigros/chart/OfficialChartParser.hpp` — official format.
- `src/chart/RpeChartParser.cpp` + `include/rechigros/chart/RpeChartParser.hpp` — RPE (root + sidecar `extra.json`).
- `src/chart/PecChartParser.cpp` + `include/rechigros/chart/PecChartParser.hpp` — PEC (plain-text editor format).
- `src/chart/PlainChartParser.cpp` + `include/rechigros/chart/PlainChartParser.hpp` — the "plain chart schema",
  a JSON object bound by name (no official header stamp).
- `src/chart/ChartLoader.cpp` — format **dispatch/detection** (`detectFormat`, switch over `ChartFormat`).
- `src/chart/RpePackage.cpp` + `include/rechigros/chart/RpePackage.hpp` — RPE pack-root / `extra.json` companion.
- `src/chart/RpeCompatibility.cpp` + `include/rechigros/game/RpeCompatibility.hpp` — RPE `inspect()` / dialect resolution.
- Model: `include/rechigros/game/Chart.hpp`, `Note.hpp`, `JudgeLine.hpp`, `Event.hpp`, `OfficialBlock.hpp`,
  `RpeNoiseArea.hpp`, `RpeCamera.hpp`.

**Format detection (`ChartLoader.cpp`)** decides from a 64 KiB prefix, **not** file extension:
- Not a JSON object → `PhiEdit` (plain-text → `PecChartParser::parse`).
- Top-level `formatVersion`/`FormatVersion` present → `Official`.
- `RpeChartParser::inspect()` returns `isRpe` → `Rpe`.
- Otherwise JSON object → `JsonObject` → `PlainChartParser::parse` (formatVersion stays 0).

`ChartFormat` enum: `PhiEdit, Official, Rpe, JsonObject`.

## 2. Official Phigros format handling

**Root fields** (`OfficialChartParser.cpp::parseRoot`, line ~452):
- `formatVersion` (`FormatVersion`): default **3**; only values 1 and 3 accepted, anything else forced to 3.
- `offset` (`Offset`): default 0 (chart offset seconds).
- `judgeLineList`: array of judge-line objects.
- `blockAreaList` (`BlockAreaList`): array of official block (red-zone) entries — parsed via `parseBlockAreas`.
- `attachUiElementId` per line: recorded in `chart.attachUiLineIndex[1..7]`.
- BOM (`EF BB BF`) is stripped before parsing.

**Note fields** (`parseNote`, line ~45):
- `type` (`Type`, default 1) → 1 tap, 2 drag, 3 hold, 4 flick.
- `time` (`Time`), `holdTime` (`HoldTime`), `positionX` (`PositionX`).
- `speed` (`Speed`, default 1), `isFake` (`IsFake`/`fake`), `alpha` (default 1), `size` (default 1),
  `xScale` (`XScale`), `yOffset` (`YOffset`/`offsetY`), `visibleTime` (`VisibleTime`, default -1),
  `judgeArea` (`JudgeArea`, default 1).
- Notes are split by `notesAbove` (`above`) vs `notesBelow` arrays.

**Judge line fields** (`parseLine`, line ~53):
- `bpm` (`BPM`, default 120; `<=0` → 120).
- `invertRotation=false`, `isCover=true` (official defaults), `index`.
- Event arrays: `judgeLineDisappearEvents`/`disappearEvents`, `judgeLineMoveXEvents`,
  `judgeLineMoveYEvents`, `judgeLineRotateEvents`/`rotateEvents`.
- `speedEvents` (`SpeedEvents`/`speed`).

**Event types**: `LineEvent` (startTime/endTime/start/end + easing), `MoveEvent`, `SpeedEvent`, `ColorEvent`,
`TextEvent`, `GifEvent` (see `Event.hpp`). Easing: `EasingSpec { type, left, right, bezier, bezierPoints,
bezierLut, customCurve }`.

**Time units / secondsPerTick / 60/32/bpm**:
- `GameConstants.hpp`: `PGR_BEAT = 1.875` (= **60/32**); `PGR_WIDTH = 0.05625F` (= 9/160); `PGR_HEIGHT = 0.6F`.
- `BpmTimeline` maps **beats → seconds**; official per-line `bpm` uses `beatToSec` with `60/bpm` (see
  `ChartLoader.cpp::parseBpmSegments`, `segment.beatTime = 60.0 / bpm`).
- **RPE internal beat** = 1/32 of a musical beat: `parseBeat()` in `RpeChartParser.cpp` **multiplies by 32**
  (`return beat * 32.0;`). RPE `BpmConverter` computes seconds with `PGR_BEAT / bpm` (`seconds_[i] += Δbeat *
  (PGR_BEAT / bpm)`), default BPM **120**.
- RPE speed events are divided by **4.5** (`event.value /= 4.5; event.endValue /= 4.5;`).

**Move event `formatVersion` 1 vs 3 encoding** (`parseMoveEvents`, line ~37) — the key detail:
- **format 1 (packed integer)**: `start`/`end` are packed `long long` (via `llround`). For **X**:
  `packedStart % 1000` extracted, then `start = (packedStart - packedStart%1000)/1000`, and finally
  `start /= 880.0`. For **Y**: `start = packedStart % 1000`, then `start /= 520.0`. Both use `end` analogously.
  (i.e. X packed in units of 1/880, Y packed in units of 1/520.)
- **format 3 (normalized 0..1)**: X uses `start`/`end` (default 0.5); Y uses `start2`/`end2` (default 0.5).
  Both then subtract **0.5** (`event.start = start - 0.5; event.end = end - 0.5`).
- Both branches enforce `endTime >= startTime`.

**Rotate / disappear events**:
- Rotate: events read then **negated** (`event.start = -event.start; event.end = -event.end;`).
- Disappear/rotate/move events are `ensureCoverage()`-ed: sorted by `startTime`, a synthetic leading event
  (`startTime=0..first`) and trailing event (`endTime=1e9`) inserted with the fallback value so every time
  is covered. Disappear fallback is **0**.

**Coordinate units (official)**:
- Official blocks: **stage-relative 0..1 percentages**, `(0.5, 0.5)` at stage centre
  (`OfficialBlock.hpp` comment: "Geometry is expressed in stage-relative 0..1 percentages ... resolved into
  screen pixels each frame"). `bottomLeftPercentage` defaults (0,0), `topRightPercentage` defaults (1,1).
- Official move events produce normalized 0..1 line positions (via the format-1 / format-3 conversions above).
- Note `positionX` is in stage units (normalized by renderer).

## 3. Block area / 噪域 implementation

**Yes — ReChigros has a full block-area / 噪域 implementation.** Two distinct mechanisms:

- **Official `OfficialBlock` (red zone)** — `include/rechigros/game/OfficialBlock.hpp`, `src/core/OfficialBlock.cpp`.
  - Fields: `bottomLeftX/Y`, `topRightX/Y`, `appearTime`, `enableTime`, `disableTime` (default `3.402823466e+38`),
    `disappearTime` (default `3.402823466e+38`), `isSubtract`.
  - Transform tracks: `rotateEvents` (anchor + rotation deg + easeType), `moveEvents` (endPosition + easeTypeX/Y),
    `scaleEvents` (anchor + scale + easeTypeX/Y).
  - Touch semantics: touch inside an active normal block is **swallowed** unless inside an odd number of subtract
    blocks (a hole); judgement is suppressed (`tryGetBlockingBlock`, `containsOriginal`, `containsInset`).
  - Constants: `TOUCH_INSET_SCREEN_HEIGHT_RATIO = 0.05F`, `DISABLED_SHOW_DURATION = 0.5F`,
    `READY_LEAD_DURATION = 0.5F`; phases 0=disabled, 1=ready, 2=active.
  - Located via `blockAreaList` / `BlockAreaList` in the official root (`Chart.blockAreaList`).

- **RPE 噪域 (`RpeNoiseArea`)** — `include/rechigros/game/RpeNoiseArea.hpp`, `src/core/RpeNoiseArea.cpp`,
  `RpeNoiseCoverage.cpp`, plus render passes `src/render/fx/RpeNoise*.cpp`.
  - Area: `name`, `layerId` (default `"default"`), `left/bottom/right/top` (normalized), `appear/disappear`,
    `invert`, `intervals` (`activeIntervals`), and transform tracks `moveX/moveY/rotate/scaleX/scaleY`.
  - Layers: `RpeNoiseLayer { id, name, skin, channel (default "normal"), parameters }`, from `noiseAreaLayers`;
    options `noiseAreaOptions.ignoreTripleInversion`.
  - Sample/touch: `RpeNoiseRuntime::sample(seconds)`, `rpeNoiseDisplaySample` (aspect clamp `min(1, aspect/1.5)`),
    `rpeNoiseContains`, `rpeNoiseGroupCovered`, `rpeNoiseTouchBlocked` (default aspect **1.5**, inset **0.0**).
  - Noise states: `Disabled, Ready, Active, HiddenBefore, HiddenAfter`; default alpha **0.4**, readyFlash
    **0.5** s, showProgress clamp over **0.5 s**; ready activation mix `(1+cos(phase*π*6))*0.5`.
  - Render: `RpeNoisePass`, `RpeNoiseMaterial`, `RpeNoiseShader`, `RpeNoisePadding`, `RpeNoiseCompatibility`.

## 4. Coordinate system, BPM handling, event evaluation

**Coordinate systems**:
- Official stage: `PGR_WIDTH = 0.05625`, `PGR_HEIGHT = 0.6`, `PGR_BEAT = 1.875`, stage centre (0.5, 0.5).
- RPE stage: `RPE_WIDTH = 1350.0F`, `RPE_HEIGHT = 900.0F`, `HEIGHT_RATIO = 0.83175F`,
  `SPEED_RATIO = 10.0F / 45.0F / HEIGHT_RATIO`.
- RPE move X events are divided by `RPE_WIDTH`; Y by `RPE_HEIGHT`. Note X is normalized by a horizontal unit:
  Next-dialect `PGR_WIDTH * RPE_WIDTH`, Legacy `670.0 * (9.0/80.0)`.
- Note geometry: `NoteGeometry.hpp` defines `SpeedBasis { Render, Control, Judge }` — three non-interchangeable
  speed rules: Render `(useOfficialSpeed ? 1 : speed)*scrollSpeed`; Control `(isHold && useOfficialSpeed ? 1 :
  speed)*scrollSpeed`; Judge `speed*scrollSpeed`.
- Camera: `RpeCamera.hpp` — `RPE_CAMERA_DEFAULT_FOV = 2*atan(450/1000)*180/π` ≈ **51.9°**, near **1.0**, far
  **150000.0**, default z **1000.0**.

**BPM handling**:
- `BpmTimeline` stores sorted `(beats, bpms, seconds)` triples; `beatToSec`/`secToBeat` linear within segments.
- Official: per-judge-line `bpm`; `JudgeLine::sec2beat`/`beat2sec` and `globalSec2beat`/`globalBeat2sec`.
- RPE: `BpmConverter` over `BPMList` (`bpm` + `startTime`/`time`/`beat`); default point `{0, 120}`;
  `normBeat(beat, timeBaseBpm) = beatToSec(beat)/(PGR_BEAT/bpm)`.
- RPE `bpmfactor` on the line stretches everything: `line->bpm = baseBpm / bpmfactor`, and authored times stay
  on the chart base while `line.bpm` maps to seconds at runtime. `rotateWithFather` defaults to **true** when
  `rpeVersion >= 163`.

**Event evaluation** (`EventUtils`, `EventCursor`, `GameplaySession`):
- `EventCursor { int index; double lastTime; }` is a per-list monotonic cursor reused for finite non-decreasing
  queries.
- `EventUtils::applyEasing(progress, event)`, `getEventVal`, `getMoveEventVal1/2` (with/without cursor),
  `getColorVal`, `getTextVal`, `getGifVal`, `speedAt`, `initSpeedEvents`, `getFloorPosition`.
- Monotonic variants: `floorPositionMonotonic` (single list and per-layer with `layerIndices`),
  `speedAtLayersStart/End`, and `mergeSpeedLayers` which sums per-layer speed over the union of boundary
  times (re-expressed as piecewise segments; constant-speed type 0, linear type ≤1, higher easings defer to
  the shared evaluator).
- RPE speed layers are merged into a single `speedEvents` list; `sampledIntegral = true`; legacy height-mode
  is re-sampled at every boundary + sign change (`buildLegacySpeedHeightLayer`).

## 5. RPE support

**Yes.** `RpeChartParser` supports two dialects (`RpeDialect { Auto, Legacy, Next }`, names `legacy`/`legacy17`/
`next`) resolved from `RpeFormatInfo` (`hasNextFeatures`, `hasAttachUi`, `hasRootEffects`, `version`).

**RPE root structure** (`RpeChartParser.cpp::parseRoot`, line ~1547):
- `META`/`meta`: `offset` (divided by **1000**, i.e. ms→s), `RPEVersion`/`rpeVersion`/`version` (default **160**).
- `BPMList`/`bpmList`: list of `{bpm, startTime|time|beat}`.
- Lines: `judgeLineList`/`JudgeLineList`/`judgeLines`/`judgeLinesList`/`lines`.
- Noise: `blockAreaList`/`BlockAreaList`/`noiseAreas`; `noiseAreaLayers`; `noiseAreaOptions`.
- Effects: root `effects`/`shaderEvents`, `META.effects`, and per-line `extended.paintEvents`.
- `globalEvents` → `rpeCamera` (camera tracks) and `rpeGlobalEventsJson`.
- `chart.rpeVersion` default **160** (`Chart.rpeVersion{160}`).

**Judge line (RPE)** — `parseJudgeLine`:
- `bpmfactor`, `zOrder`/`z`/`order`, `isCover`, `father`/`parent`, `rotateWithFather`, `anchor {x,y}` (default 0.5,0.5),
  `attachUI`, texture `Texture`/`texture` (defaults `line.png`), note control tracks
  (`alphaControl`, `sizeControl`, `posControl`, `yControl`, `skewControl`, `judgeAreaControl`).
- Event layers: `eventLayers`/`EventLayers`/`layers`, each with `rotateEvents`, `alphaEvents`/`opacityEvents`,
  `moveXEvents`, `moveYEvents`, `speedEvents`; if no event layers, the line object itself is used.
- Alpha: `alphaEvents` → falls back to `judgeLineDisappearEvents`; Legacy uses **255-unit** (`(1-v)*255`),
  Next uses 0..1 (`(1-v)`), auto uses `trunc` then divide-by-255 for values outside `(-2.5, 1.5]`.
- `extended`: `scaleXEvents`/`scaleYEvents`, `scaleEvents` (combined 2D), `inclineEvents`/`tiltEvents`/
  `skewEvents` (degrees→radians), `colorEvents`, `textEvents`, `gifEvents`.
- Line `skew` (degrees) is folded into incline events.

**RPE note** — `parseNote` (line ~1251):
- `type`: 0..3 zero-based is shifted +1; then 1=tap, 2=hold, 3=flick, 4=drag; out-of-range discarded.
- `time`/`startTime`/`t` → global beat (×32), then `normBeat` to seconds. Hold: `holdTime`/`endTime`/`hold`*32.
- `speed` (default 1), `positionX` (normalized), `isFake`, `size`/`width`/`xScale` (sets `xScale`),
  `alpha`/`opacity` (default **255**, `trunc(alpha)/255`, clamped 0..1), `visibleTime` (default -1),
  `yOffset` (divided by `RPE_HEIGHT`), `hitsound`, `judgeArea`, `tint`, `hitEffectTint`/`tintHitEffects`.
- Notes: `notesAbove`/`notesBelow` (split) or `notes`/`noteList` (combined, split by `isAbove`/`above`).

**Easing**: `parseEasing` reads `easingType`/`easing`/`ease` (one-based for speed, zero-based otherwise),
`easingLeft`/`left`/`clipStart`, `easingRight`/`right`/`clipEnd`, `bezier`/`useBezier`, `bezierPoints`; plus
`parseRpeCustomCurve` / custom curve support.

**Shaders**: `kShaderNames` list of 50 presets (chromatic, circle_blur, fisheye, glitch, grayscale, noise,
pixel, radial_blur, shockwave, vignette, `_2` clones, liquid, flowing, image_noise, snow, glow_effect, flip,
night_vision, scanline, rain, rainbow, flare, underwater, fog, kaleidoscope, emboss, sobel, oil_painting,
distortion, hologram, burn, camera, lightning, old_tv, bokeh, neon, heat_distortion, rays, color_shift, wave,
two_tone). `clone` → `_2`; `>= 20` → `_pr.glsl`.

**Extra/sidecar** (`applyPrprExtra`, `ChartLoader.cpp`): `extra.json` holds `bpm` segments, `effects`
(`shader`, `order`, `line`, `startTime`/`endTime` beat triples, `global`, `vars`), and `videos`
(`path`, `time`, `scale`, `alpha`/`dim` tracks, `attach.line`).

## 6. ReChigros tests (list)

From `tests/CMakeLists.txt` (CTest targets):
- `rechigros_core_tests` — `CoreTests.cpp` (also exercises the PEC parser).
- `rechigros_chart_tests` — `ChartParserTests.cpp`.
- `rechigros_rpe_compatibility_tests` — `RpeCompatibilityTests.cpp`.
- `rechigros_rpe_curve_tests` — `RpeCurveTests.cpp`.
- `rechigros_rpe_geometry_tests` — `RpeGeometryTests.cpp` + `RpeGeometrySpriteStub.cpp` (+ `NoteBatch.cpp`).
- `rechigros_rpe_parser_units_tests` — `RpeParserUnitsTests.cpp`.
- `rechigros_rpe_resource_tests` — `RpeResourceTests.cpp`.
- `rechigros_platform_tests` — `PlatformTests.cpp`.
- `rechigros_audio_tests` — `AudioTests.cpp`.
- `rechigros_ohaudio_tests` — `OHAudioTests.cpp` (+ `MiniaudioTestImpl.c`).
- `rechigros_rpe_effect_tests` — `RpeEffectTests.cpp` + `RpeNoiseIntegrationTests.cpp` (also run with `--gl`).
- `rechigros_transition_tests` — `TransitionTests.cpp`.
- `rechigros_level_effect_tests` — `LevelEffectTests.cpp`.
- `rechigros_app_data_tests` — `AppDataTests.cpp` (+ `InfoFile.cpp`, `ChartLibrary.cpp`, `Settings.cpp`,
  `SmoothingClock.cpp`, `Replay.cpp`).
- `rechigros_skin_tests` — `SkinConfigTests.cpp` (+ `SkinConfig.cpp`).
- `rechigros_mvc_ui_tests` — `MvcUiTests.cpp`.
- `rechigros_import_check` — `ImportCheck` tool (linked target, registered as a test).

Test fixtures (JSON/packs) live under `tests/fixtures/`: `plain.json`, `hold*.json`, `rotated*.json`,
`fade*.json`, `redzone*.json`, `chapter9_redzone.json`, `hud_matrix.json`, `rpe_*` packs,
`rpe_noise*` packs, `rpe_shaders`, `bloom_pack`, `gif_pack`, `vignette_pack`, `skin*` packs, etc.

**Build**: `cmake -S . -B build/desktop -G Ninja -DCMAKE_BUILD_TYPE=Release; cmake --build; ctest`.
Options: `RECHIGROS_BUILD_APP` (ON), `RECHIGROS_BUILD_TESTS` (ON), `RECHIGROS_USE_SYSTEM_SDL`,
`RECHIGROS_ENABLE_ASAN`, `RECHIGROS_ENABLE_LTO` (ON). C++20, `nlohmann/json`, miniz, CTest.

---

# Part 2 — Phi-TKC (Tauri/web visual + interaction reference)

Phi-TKC is a **chart renderer/workbench**, not a chart editor. The "editor workspace" analog is its
render **workbench** (chart metadata rail + settings column + category wheel). Pages are Vue Router routes.

## 2.1 Color palette (exact hex)

Two palettes coexist:

**(a) MD3 Dark baseline** (`src/theme.ts`, comment "MD3 Dark theme - Baseline tonal palette"):
- background `#0d0d0d`, surface `#141414`, surface-variant `#1e1e1e`, surface-bright `#2a2a2a`,
  surface-container `#1a1a1a`, surface-container-lowest `#0f0f0f`, surface-container-low `#181818`,
  surface-container-high `#222222`, surface-container-highest `#2d2d2d`
- primary `#82b1ff`, on-primary `#002f65`, primary-container `#00458e`, on-primary-container `#d1e4ff`
- secondary `#bfc6dc`, on-secondary `#293041`, secondary-container `#3f4759`, on-secondary-container `#dae2f9`
- tertiary `#ddbce0`, on-tertiary `#3f2844`, tertiary-container `#573e5c`, on-tertiary-container `#fad8fd`
- error `#ffb4ab`, on-error `#690005`, error-container `#93000a`, on-error-container `#ffdad6`
- success `#7dd87d`, warning `#ffb86b`, info `#82b1ff`
- outline `#8e9099`, outline-variant `#44474e`, on-background `#e3e2e6`, on-surface `#e3e2e6`,
  on-surface-variant `#c4c6d0`

**(b) Runtime CSS variables** (`src/assets/main.css` `:root` defaults; overwritten at runtime by
`App.vue::updateCssVariables` from the wallpaper-derived theme — see `src/themeColor.js`):
- `--main-color: #39c8bb`; `--bg-color: #222222`; `--sub-color: #938cbb`
- RGB forms: `--main-color-rgb: 57, 200, 187`; `--bg-color-rgb: 34, 34, 34`; `--sub-color-rgb: 147, 140, 187`
- `App.vue::updateVuetifyTheme` sets Vuetify palette from these: primary = mainColor, secondary = tertiary =
  subColor, info = mainColor, background = bgColor, and surfaces = `shade(bgColor, ±amount)` with amounts
  **0.04, 0.1, 0.16, 0.07, -0.06, 0.03, 0.14, 0.2**.
- Hand overlay defaults (`renderAppearance.ts`): `handLeftColor: #3380FF`, `handRightColor: #FF99B3`.
- Background default `backgroundColor: '#000000'` (`ConfigView.vue`).

## 2.2 Fonts, sizes, weights, spacing, radii, tilt angles, dividers, background

**Font stack** (`main.css`): `'Segoe UI', 'Microsoft YaHei', 'PingFang SC', system-ui, sans-serif`.
Vuetify `.v-application` forced to the same stack. Packaged TTFs: `src/assets/Ubuntu-Regular.ttf`
and `src-tauri/assets/font.ttf`, `halva.ttf`. Monospace: `'Consolas', monospace` (chart IDs in `RPEView.vue`).

**Text sizes/weights** (exact):
- `.text-sm`: 12 px, `rgba(main, 0.5)`.
- `.text-base`: 14 px.
- `.text-title`: 18 px, weight **600**.
- `.bar-btn`: 13 px, weight **500**; `.bar-btn-filled`: weight **600**.
- `.shelf-label`: 22 px, weight **600**, letter-spacing **0.5px**.
- `.config-title`: 22 px, weight **700**.
- `.config-title` (workbench): 17 px.
- `.field-label`: 12 px, weight **800**, `text-transform: uppercase`, letter-spacing **0.5px**.
- `.book-title`: 16 px, weight **600**; `.book-desc`: 12 px.
- `.empty-title`: 22 px, weight **600**.
- `.chart-name`: 18 px, weight **600**; `.chart-id`: 12 px.
- `.render-header h3`: 18 px, weight **600**.
- `.info-label`/`.info-value`: 13 px.
- `.progress-text`: 12 px.
- `.category-wheel__item`: `clamp(10px, 3.8cqh, 13px)`, weight **600**, line-height 1.
- `.tk-bottomnav-btn span`: 11 px, weight **600**.
- `.v-btn`: `letter-spacing: 0.1px`, `text-transform: none`.

**Spacing / radii**:
- Flex gaps: `.flex-row`/`.flex-col` **8px**; `.bar-left`/`.bar-right` **8px**; `.render-actions` **10px**;
  `.field-group` **6px**; `.config-section` **16px**; `.config-form` **20px**; `.config-grid` **24px**.
- `.v-list-item`: `margin: 2px 8px`, `border-radius: 12px`.
- `.v-btn`/`.bar-btn`/`.v-tab`: `border-radius: 20px` (buttons) / 12px (tabs, list items, fields, switches).
- `.v-field--variant-filled`: `border-radius: 12px`.
- `.fluent-glass` / `.v-dialog ... v-card` / `.v-snackbar__wrapper` / `.bookshelf` / `.book-card` / `.book-face` /
  `.drop-zone`: `border-radius: 16px`.
- `.config-card` (non-workbench): `border-radius: 28px`, `padding: 32px`.
- `.render-card`: `border-radius: 28px`, `max-width: 900px`, `min-height: 360px`.
- `.config-card` (workbench): `border-radius: 20px`, `padding: 14px`.
- `.render-forward-action`: `112px × 52px`, `border-radius: 16px`, font 16 px weight **700**.

**Tilt angles / component tilt**:
- The **category wheel** uses angular slots (`categoryWheel.css`): `--wheel-step: 6deg` collapsed,
  **10deg** expanded (`--wheel-angle`, `cos()`/`sin()` trig). Wheel geometry: `--wheel-crown: 46px` →
  **100px** expanded; `--wheel-radius: min(260px, 72cqh)`; icon radius `wheel-radius - icon-size*0.76`;
  label cap radius `wheel-radius + label-gap(9px) + label-half`; toggle `29px × 42px`, `border-radius: 11px`.
- `.wheel-slot` hidden blur `blur(5px)`.
- No other explicit component tilt angles; the workbench uses translate/scale (not rotation) for rail motion.

**Divider styles**:
- `.v-divider`: `border-color: rgba(main-color-rgb, 0.15)`.
- `.info-row`: `border-bottom: 1px solid rgba(main-color-rgb, 0.05)`.
- `.tk-nav`: `border-right: 1px solid rgba(main-color-rgb, 0.12)`.
- `.tk-appbar`: `box-shadow: inset 0 -1px 0 rgba(main-color-rgb, 0.12)`; `.tk-bottomnav`:
  `box-shadow: inset 0 1px 0 rgba(main-color-rgb, 0.14)`.
- `.book-face`: `border: 1px solid rgba(main-color-rgb, 0.08)`.

**Background treatment**:
- Layered: `.custom-bg-layer` (fixed, `cover`, `center`, `no-repeat`, `background-attachment: fixed`,
  transition 0.3s) + `.custom-bg-overlay` (fixed radial-gradient `ellipse at center`: transparent 0%,
  `rgba(13,13,13,0.4)` 40%, `rgba(13,13,13,0.92)` 100%).
- Glass (Fluent) classes: `.fluent-glass`, `.static-glass`, `.blur-glass`, `.clear-glass` with
  `--glass-tint-strength` (default 1) and `--glass-blur-strength` (default 1):
  - `.fluent-glass`: background `rgba(bg, clamp(0, 0.2*tint, 1))`, `box-shadow: 0 8px 24px rgba(bg, 0.1)`,
    `backdrop-filter: blur(3px*strength)`, hover blur **10px**, hover shadow `0 8px 24px rgba(bg, 0.35)`,
    `border: 1px solid rgba(main, 0.03)` (hover `rgba(main, 0.8)`).
  - `.static-glass`: blur **3px**, shadow `0 8px 24px rgba(255,255,255,0.1)`.
  - `.blur-glass`: blur **28px**, `border: 1px solid rgba(main, 0.2)`.
  - `.clear-glass`: tint 0.08, blur **1px**.
- Mouse-follow highlight: `.glass::after`, 800px radial gradient, opacity driven by `--highlight-opacity`.
- Scrollbars hidden (`scrollbar-width: none`, `::-webkit-scrollbar { display:none }`).

## 2.3 Screens/pages and layout

Routes (`src/router/index.ts`):
- `/` → `RenderView.vue` (name `render`) — the **main render workbench / "home"**.
- `/rpe` → `RPEView.vue` (name `rpe`) — **RPE chart list**; redirects to render on mobile.
- `/tasks` → `TasksView.vue` (name `tasks`) — task list / progress.
- `/batch` → `BatchRenderView.vue` (name `batch-render`) — batch render.
- `/setting` → `Setting.vue` (name `setting`) — settings.
- `/about` → `AboutView.vue` (name `about`).

**App shell** (`App.vue`):
- Desktop: permanent `v-navigation-drawer` (`width="250"`, `rail-width="64"`, rail, expand-on-hover unless the
  render workbench is active) with logo + nav items (render, rpe, tasks, batch-render, about; + settings in
  append). `tk-nav` glass.
- Mobile (iOS/iPadOS/Android): `v-app-bar` height **64** (desktop **56**) + bottom nav height **58** + bottom
  inset. Bottom-nav buttons: `height: 50px`, `margin: 4px 3px`, `border-radius: 12px`, icon size **22**.

**RenderView four-step flow** (`steps = ['choose','config','options','render']`), panels slide horizontally
(`translateX`, 500ms, `cubic-bezier(0.65,0,0.35,1)`):
1. **Choose (Bookshelf)** — `clear-glass` bookshelf, `shelf-label`, two `book-card`s (Archive `.zip/.pez`,
   Folder). File drag-and-drop overlay.
2. **Config (chart metadata)** — `fluent-glass` config card, illustration cover (`aspect-ratio: 16/9`,
   `border-radius: 10px`), fields: chart name, level, charter, composer, tip, background-dim slider (0..100),
   hold-head-partial-cover switch, illustrator credit.
3. **Options** — `ConfigView` (the big settings panel).
4. **Render** — `fluent-glass` card: left cover (`width: 40%`) + right info (`width: 60%`, `padding: 28px`),
   progress bar (height 6) + status text + actions.

**Editor workspace layout (render workbench)** — active when `(!mobile || ipad) && width > 599px` (iPad) or
`> 663px` (desktop):
- Layout variables (`RenderView.vue`): `--workbench-gutter: clamp(12px, 2vw, 24px)`;
  `--chart-rail-width: clamp(240px, 36%, 340px)`; `--workbench-action-height: 116px`;
  `--workbench-duration: 300ms`; `--workbench-ease: cubic-bezier(0.65,0,0.35,1)`;
  `--workbench-ease-in: cubic-bezier(0.55,0.055,0.675,0.19)`.
- The metadata card slides to a **right rail** (`left: calc(100% - rail-width - gutter)`, `bottom:
  calc(action-height + 2*gutter)`); wheel-expanded shrinks it (`translateX(3px) scale(0.975)`, brightness
  `0.87`, blur `0.6px*strength`).
- The settings column sits left of the rail; config card non-rail uses grid `0.82fr / 1.18fr`.
- ConfigView categories (wheel): **output, recording, game, graphics, player, analysis, hdr, debug** (icons:
  `mdi-video-outline, mdi-music-note, mdi-gamepad-variant-outline, mdi-palette-outline, mdi-account-outline,
  mdi-music-note-eighth, mdi-white-balance-sunny, mdi-bug-outline`).
- Non-workbench narrow layout: horizontal category bar (`.cat-bar`, `clear-glass`, `border: 1px solid
  rgba(main,0.15)`).

**RPEView (chart list)**: `rpe-container` `max-width: 1100px`, `padding: 24px`, gap **16px**; each
`.chart-card` row: cover `width: 35%` (`min-height: 180px`) + content `width: 65%` (`padding: 20px`, gap 8px);
name 18px/600, id 12px Consolas; render button.

**TasksView / BatchRenderView / Setting / About**: additional management/render pages (1184/1413/1253/478
lines); TasksView lists tasks with status types (`pending, loading, mixing, finalizing, rendering, done,
canceled, failed`), BatchRenderView batches charts, Setting holds app settings.

## 2.4 Interaction patterns

- **Selection**: Vuetify controls bound with `v-model`; category wheel selection via click / wheel / keyboard
  (`ArrowUp/Down`, `Home/End`, `Escape`) / drag (pointer angle rotation, 9px drag threshold, 350ms hold-to-open,
  450ms consumed-click guard, `setPointerCapture`).
- **Dragging**: wheel drag rotates by pointer angle; file drag-and-drop via Tauri `onDragDropEvent`; charts
  may be dragged into the choose step.
- **Timeline / rhythm analysis** (`rhythmConfig.ts`, `ConfigView.vue`): a rhythm-analysis strip appended under
  the output; shows BPM, beat guides, selected note types (`tap, drag, hold, flick`); speed independent of
  playback; `rhythmSpeed` default and note-type multi-select. HUD time/progress text toggles
  (`showProgressText`, `showTimeText`, `bar`).
- **Undo/redo**: **not present** — Phi-TKC is a renderer/workbench, not an editor; no undo/redo history exists.
- **Inspector / property panel**: the `ConfigView` is the property panel (one panel per category, revealed via
  the wheel or category bar); presets persisted to `#render-preset-controls`; `buildConfig()` assembles
  `RenderConfig`.
- **Presets**: render presets saved/loaded (`preset-target`, preset drawer).
- **Playback**: `play` (long-press on mobile 600ms, right-click on desktop) and `preview` (autoplay) buttons.

## 2.5 Note / judge-line visual assets

**ResPack (note + hit-effect) assets** — two copies: `public/respack/` (web) and `src-tauri/assets/respack/`
(native). Files:
- `click.png` (tap) — 4062 B; `click_mh.png` (moved/high) — 18878 B
- `drag.png` — 942 B; `drag_mh.png` — 16033 B
- `flick.png` — 7508 B; `flick_mh.png` — 33525 B
- `hold.png` — 1251007 B; `hold_mh.png` — 1165027 B
- `hit_fx.png` — 375731 B
- sounds: `click.ogg` (5823 B), `drag.ogg` (10693 B), `flick.ogg` (8519 B)
- `info.yml`: `name: "Phigros Official"`, `author: PigeonGames`, **`hitFx: [5, 6]`**, **`holdAtlas: [50, 50]`**,
  **`holdAtlasMH: [98, 98]`**.

So the four note types are **tap/click, drag, flick, hold**, each with a normal and a "MH" (moved/high) sprite,
plus a `hit_fx` sprite and per-type hit sounds. Note skin/hit-fx credit in ReChigros README says note skin +
hitFx were drawn by BANAPLE.

**Judge line / HUD assets** (`src-tauri/assets/`): `back.png`, `edit.png`, `info.png`, `ok.png`, `error.png`,
`warn.png`, `resume.png`, `retry.png`, `retry_phira.png`, `proceed.png`, `proceed_phira.png`,
`Introduction.png`, `player.jpg`, `phitk_ai_model.bin`, `font.ttf`, `halva.ttf`.
- **Rank icons** (`assets/rank/`): A, B, C, S, V, F, FC, phi, golden, green, blue, red, rainbow, white.
- **Audio**: `click.ogg`, `drag.ogg`, `flick.ogg`, `switch.ogg`, `ending.mp3`.

## 2.6 HUD layout during play

The HUD is a layered set of independently toggleable and HDR-adjustable elements, modeled in
`src/model.ts` / `renderAppearance.ts`:

- **UI elements** (`HdrUiKey`): `score, combo, name, level, line, pb, pause, progressText, timeText, bar,
  scoreAim, watermark`. Render config flags: `uiScore, uiName, uiLine, uiLevel, uiCombo, uiPb, uiPause, bar,
  showProgressText, showTimeText, watermark, combo, flidX`.
- **Hand indicator**: `handIndicator { left, right }`; hand-split color/opacity `handLeftColor/#3380FF`,
  `handRightColor/#FF99B3`, opacity defaults 1.
- **Rhythm analysis strip**: `rhythm { metronome, note, value }`.
- **Block area / 噪域**: top-level HUD layer `blockArea`; toggle `uiBlockArea` and `blockAreaUi`
  ("UI显示在噪域上层" — draw the HUD above the blockArea effect). HUD can be drawn over/under 噪域.
- **Other layers**: `note`, `background`, `hitEffect`.
- HDR layer settings all default: `mode:'sdr', peakNits:1000, knee:0.7, power:1.7, shadowGain:1, chromaScale:1,
  gamutClip:'hard'`.
- `RenderConfig` HUD-adjacent fields: `blockAreaUi`, `chartDebug`, `chartRatio`, `combo`, `watermark`,
  `showProgressText`, `showTimeText`, `bar`, `flidX`, `hitEffectEnabled`, `noteSpeedFactor`, `noteScale`,
  `speed`, `handSplit`.

Note: Phi-TKC's actual game renderer is a bundled static library (`prpr-avc-static-lib.tar.gz`, referenced by
`scripts/`), so the precise pixel HUD layout lives in that upstream render lib (Phi-TK / Phi-TKC-render-lib),
not in the Tauri source tree; the Tauri tree enumerates the layers and their toggles/colors above.

## Additional useful Phi-TKC constants (exact)

- `conf.yml` defaults: `aggressive: true`, `playerName: awmc`, `playerRks: 16.78`, `challengeColor: rainbow`,
  `challengeRank: 13`, `multipleHint: true`, `noteScale: 1`, `offset: 0`, `particle: true`,
  `volumeMusic: 1.0`, `volumeSfx: 1.0`, `sampleCount: 1`, `fxaa: false`.
- `RhythmNoteTypes = ['tap','drag','hold','flick']`; default rhythm notes `['tap','hold']`.
- Resolution default `1920x1080`, fps default `60`, sample count default `4`.
- Audio formats `flac, mp3, aac, opus, wav, lpcm, alac`; audio bits `16/24/32`; sample rates
  `44100, 48000, 96000, 192000, 384000, 768000`.
- Challenge colors: `white, green, blue, red, golden, rainbow`.
- Glass settings: blur multiplier and tint strength both range **0–3**, default **1** (README).

---

## Quick cross-reference for the Phi-Editor project

- **Chart format parsing** — ReChigros's `src/chart/` is the authoritative, tested cross-implementation
  reference (official v1/v3, RPE, PEC, plain JSON). Key gotchas: official `formatVersion` 1 vs 3 move-event
  packed encoding (X ÷880, Y ÷520; format-3 normalized minus 0.5), RPE beat = 1/32 musical beat (×32),
  RPE speed ÷4.5, default BPM 120, `PGR_BEAT = 1.875`.
- **Block area / 噪域** — ReChigros implements both official `OfficialBlock` (0..1 percentage stage coords,
  subtract holes, inset 5% of screen height) and RPE `RpeNoiseArea` (normalized, layered, intervals, aspect 1.5).
  Phi-TKC additionally shows the *visual/UX* side: a HUD layer above/below 噪域, per-layer HDR tuning, and the
  `blockAreaUi` toggle.
- **Visual/design** — Phi-TKC's exact palette, glass system, radii, typography, and the category-wheel
  geometry are directly reusable as the iPadOS chart-editor's visual language. It is a renderer, not an
  editor, so **no undo/redo / timeline-edit / inspector patterns exist there** — those must be designed
  fresh (ReChigros has no UI editor either; its `src/app/` is a player/library UI).
- **Reuse licensing** — both references are GPL-3.0; Phi-TKC's 噪域 render style derives from Phira-Pro
  (GPL-3.0-only). Any reuse must ship under GPL-3.0 with source.
