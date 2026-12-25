# 参考索引

本项目的每条格式结论都来自下列资料之一。未在资料中出现的行为标记为"未知"，不凭空实现。

## 教程

| 来源 | 用途 | 审计产物 |
|---|---|---|
| `Phira Documents.html`（工作区根目录） | ChartInfo、RPE / PEC / Official / 噪域 / extra.json / 资源包 / 着色器参数 | `docs/_AUDIT_HTML.md`（逐节字段表，含 NOT STATED 标记） |

## 参考源码

| 来源 | 许可 | 用途 |
|---|---|---|
| `Phi-TKC-render-lib/prpr`（Rust） | GPL-3.0-only | 格式解析语义、缓动函数、噪域变换与查表、着色器参数注释、判定窗口 |
| `Phi-TKC-render-lib/prpr-avc` | GPL-3.0-only | iOS 静态库 / FFmpeg 布局（本项目未使用其视频管线） |
| `ReChigros`（C++） | GPL-3.0 | 交叉验证：Official 坐标与单位、Controls 语义、RPE 音符宽度、坐标换算 |
| `Phi-TKC`（Tauri/Vue） | GPL-3.0 | 视觉参数：配色、字体、圆角、间距、倾斜角度、HUD 布局 |

`docs/_AUDIT_REFS.md` 记录了两个工程的格式支持范围、坐标定义、许可与设计参数。

## 真实谱面

| 来源 | 数量 | 结果 |
|---|---|---|
| `resource/*.pez`、根目录 `DesultorySignals.technoplanet-AT.pez`、`output/*.pez`、`output/*.zip` | 18 | 全部为 ZIP；16 个 Official、2 个 RPE；10 个含 `blockAreaList`；3 个含 `extra.json` |

`docs/_AUDIT_SAMPLES.md` 是逐文件审计表，`docs/SAMPLE_COMPATIBILITY.md` 是回归结果。

## 从资料中得到的关键事实（摘录）

- Official 时间单位是 tick（`60 / 32 / bpm` 秒），不是毫秒；真实样本中的 `time` 是整数 tick。
- Official 音符类型：1 Tap / 2 Drag / 3 Hold / 4 Flick；RPE：1 Tap / 2 Hold / 3 Flick / 4 Drag。
- Official Move 事件 v1 为整数打包 `x=(v-v%1000)/1000, y=v%1000`，除以 880 / 520；v3 为 `start/end/start2/end2` 再减 0.5。
- RPE 判定线 `bpmfactor`：教程文字明确"当前 BPM = nowBpm / bpmfactor"。
- 噪域缓动 0–14 使用 101 项查表（采样间隔 0.01），13 = Zero、14 = One；与 RPE 的 29 种缓动是两套编号。
- 真实谱面包普遍使用 `info.txt`（不是 `info.yml`），且谱面文件名常为曲名而非 `chart.json`。
- 内置着色器参数注释格式为 `uniform <type> <name>; // %默认值%`。
