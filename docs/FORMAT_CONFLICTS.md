# 资料冲突与处理决定

每条记录：冲突 → 证据 → 最终选择 → 影响 → 后续验证方式。

## 1. `bpmfactor`：文字说除法，示例代码有乘法

- **证据**：教程 5.1 判定线字段说明原文「判定线的当前 BPM 为 nowBpm / bpmfactor，而非 nowBpm * bpmfactor」；同文档两段示例代码一段用 `e.bpm * bpmfactor`，另一段用 `e.bpm / bpmfactor`。prpr `core.rs::BpmList::scaled` 的注释与实现均为除法。
- **选择**：除法。实现于 `Core/src/time.rs::BpmList::scaled` 与 `Core/src/parse.rs::rpe_line_bpm_list`。
- **影响**：`bpmfactor != 1` 的判定线时间映射；`bpmfactor <= 0` 或缺失按 1 处理（结构体默认值是 0，不能直接使用）。
- **测试**：`time::tests::bpmfactor_scales_time_by_division`、`f03_bpmfactor_non_one_divides`。

## 2. `rotateWithFather`：字段表默认 true，正文说缺失应为 false

- **证据**：教程字段表默认 `true`（163 加入）；正文「字段不存在应视为 false（兼容 163 以前版本）」。
- **选择**：模型用 `Option<bool>` 保留"缺失"与"显式 false"的区别，不强行归一化。新建判定线不写该字段。运行时的继承规则按"缺失 = false"。
- **影响**：旧谱面与新谱面在父线旋转继承上的差异；序列化往返时保持原样。
- **测试**：`f14_rotate_with_father_missing_is_distinguishable`。

## 3. Official 旋转事件符号：prpr 不取负，ReChigros 取负

- **证据**：prpr `parse/pgr.rs::parse_float_events` 直接使用 `start/end`；ReChigros `OfficialChartParser.cpp` 对 `judgeLineRotateEvents` 取负（`event.start = -event.start`）。
- **选择**：快照按 prpr（不取负）输出，因为视觉参考是 Phi-TKC。
- **状态**：**未用官方运行时验证**。记录在 `KNOWN_LIMITATIONS.md`，需要真机对比帧后才能定论。

## 4. RPE `yOffset` 的倍率

- **证据**：需求书 `ActualYOffset = yOffset × speed`；ReChigros `NoteGeometry.cpp` 中 `distance = (floorDiff + yOffset) * speed`；prpr `parse/rpe.rs` 把 `y_offset*2/900*speed` 同时放进 `height`（之后又乘 `spd`）与 `translation.y`。
- **选择**：按需求书与 ReChigros：`yOffset` 只计一次，`chartY = (floorDiff * speed + yOffset * speed * 2/900) / aspect`。
- **影响**：`yOffset != 0` 的音符纵向位置与 prpr 参考可能不同。
- **状态**：**未做视觉对比**。

## 5. 内置着色器默认值：需求书 vs 实际 shader 源码

| 着色器 | 参数 | 需求书 | 实际源码（prpr `core/shaders/*.glsl`） |
|---|---|---|---|
| `glitch` | `power` | 0.3 | 0.03 |
| `radialBlur` | `sampleCount` | 3 | 6 |
| `chromatic` | `sampleCount` | 3 | 3（一致） |

- **选择**：以实际 shader 源码为准（`Core/shaders/`，参数由 `// %...%` 注释解析）。
- **测试**：`effect::tests::builtin_defaults_differ_from_the_brief_where_the_source_says_so`。

## 6. PEC offset：175 ms 还是 150 ms

- **证据**：教程「实际计算时减去 175」；prpr `parse/pec.rs` 用 `offset/1000 - 0.15`。
- **选择**：两种都实现（`PecOffsetMode::Tutorial175` / `Reference150`），默认用参考运行时的 150 ms，教程值可通过配置切换。
- **影响**：PEC 谱面整体时间平移 25 ms。

## 7. PEC 音符 X 与事件坐标不同

- **证据**：教程称文件坐标中心 1024、范围 0–2048；prpr 对 `n` 行 X 除以 1024（得到 -1..1），对 `cp/cm` 用 `x/2048*2-1`。教程示例 `n1 0 0.500 -40.000 1 0` 的 X 是 -40（编辑器坐标）。
- **选择**：音符 X 用编辑器坐标（`x/1024`），事件坐标用文件坐标（`0..2048`）。两者都按各自换算。
- **测试**：`pec::tests::coordinates_map_between_editor_and_file`。

## 8. Official 最后一个速度事件按秒积分

- **证据**：prpr `parse/pgr.rs::parse_speed_events` 最后一个关键帧 `pos + (max_time - last.start_time*r) * last.value`，即按秒而非 tick；其它事件按 `(end-start)*r*value`。
- **选择**：照参考实现。
- **测试**：`runtime::tests::official_speed_height_integrates`。

## 9. 高度常量：0.6 还是 0.83175

- **证据**：教程坐标单位「高度单位 = 0.6 × 渲染高度」；prpr `HEIGHT_RATIO = 0.83175` 用于速度积分缩放；ReChigros `PGR_HEIGHT = 0.6`。
- **选择**：两者用途不同：`PGR_HEIGHT = 0.6` 是坐标单位；`HEIGHT_RATIO = 0.83175` 是速度事件到画面距离的缩放。分别实现，不混用。

## 10. 真实谱面包没有 `info.yml`

- **证据**：18 个样本全部只有 `info.txt`（`Name/Song/Picture/Chart/Level/Composer/Illustrator/Charter`）。
- **选择**：解析器优先 `info.yml`，其次 `info.txt`；导出时按谱面来源写 `info.yml`（标准 Phira 格式）。`info.txt` 的未知键保留在 `extra`。

## 11. 谱面文件名不是 `chart.json`

- **证据**：样本中的谱面 JSON 名为曲名（如 `DesultorySignals.technoplanet.json`）。
- **选择**：优先读 `info.chart` 指定的文件，其次找任意非 `extra.json` 的 `.json` / `.pec`；格式按内容识别，不看扩展名。
