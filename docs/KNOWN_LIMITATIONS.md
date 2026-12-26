# 已知限制

本文件只列**已经确认存在**的限制。未验证不等于不存在，但也未宣称存在。

## 未验证

1. **iPadOS 应用从未编译运行**。本机为 Linux，没有 iOS SDK；工作流尚未在 CI 上执行。应用源码按 SwiftUI / Metal / AVFoundation 标准 API 编写，但没有经过编译器检查。
2. **未在 iPad 7 上测量性能**。没有 60 FPS 的实测数据。
3. **视觉对比未完成**：没有用真实谱面与参考视频逐帧对比；`yOffset`、Official 旋转符号等冲突项未定论。
4. **未在真机上验证判定、触摸延迟、音频同步**。

## 功能缺口（已确认）

### 渲染

- Metal 渲染器绘制背景图、视频、判定线、音符、Hold、噪域、GIF 与 10 个内置 shader 的后处理；**未实现**：自定义 `.glsl` shader（无法在设备上转译 GLSL）、文字事件（文字在 SwiftUI 叠加层绘制）。
- 内置 shader 由 CI 用 `xcrun metal` 编译验证语法，但**视觉正确性未在真机对比**；UV 原点按 Metal 约定（左上）实现，与 GLSL（左下）在垂直方向可能镜像。
- 音符纹理为程序生成的简单形状，未加载资源包图片（`Resource` 面板可列出包内文件，但渲染器未使用）。
- 无阴影/粒子/打击特效。

### 音频

- **Opus 不能播放**：`.ogg` 中的 Vorbis 由 stb_vorbis 解码后写成临时 WAV 播放（已在真实样本上验证解码）；`.opus`（Opus 编码）仍不支持，会给出明确错误。
- OGG 解码在打开工程时同步执行（约 1 秒/首），大文件会短暂卡顿。
- 波形为单精度峰值缓存（4096 桶），无多级缓存。
- 无节拍器、无音频/输入校准 UI（`ImmersiveConfig.calibration` 字段存在但未在界面暴露）。

### 编辑器

- 预览区拖拽只做了点击选择；**没有**拖动移动音符、拉伸 Hold、画布平移缩放。
- 时间轴没有波形轨道、没有事件拖拽/缩放、没有框选与多选、没有吸附到音符/事件边界（吸附只用于录制与量化）。
- 无自动保存 / 备份 / 历史恢复；仅手动保存。
- 无撤销栈的图形化历史；撤销/重做是全局快照栈（上限 96 MB / 200 步）。
- 无快捷键；无鼠标/触控板支持。
- 故事板/Controls/特效/视频面板是列表式编辑，不是曲线拖拽编辑器。
- 噪域不能在画布上绘制，只能通过面板新增与数值编辑。
- 格式转换覆盖 RPE↔Official 与 PEC↔RPE/Official；**PEC 转换没有真实 PEC 样本验证**（工作区没有 PEC 文件），PEC 的速度单位为近似换算，转换计划中会列出。
- 试玩中 Hold 只按起始点判定，没有持续判定与松手判定。

### 沉浸编辑

- 连续 Hold 的"重叠行为"未实现可选项（`continuousHold` 固定为不重叠）。
- Drag 轨迹录入按吸附步长采样，未做手势识别。
- 工具栏隐藏时，触摸会直接进入录入；显示时 `MultiTouchView` 被禁用，满足"工具栏点击不产生音符"。
- 智能模式的 Perfect 判定使用 `JudgeEngine` 的 0.08 s 窗口与 0.07 横向容差，未完全复刻参考的复杂距离衰减公式。

### 构建

- `xtool` 路径需要 Darwin SDK（需 Apple 账户资格或 Xcode.xip），本机不可用。
- GitHub Actions 工作流尚未运行过；其中 Xcode 版本、XcodeGen 用法需要首次运行验证。
- 未生成 App Store 图标以外的启动图资源；启动屏使用 `UILaunchScreen` 空配置。

### 数据

- `ChartInfo` 的时间戳字段（`created/updated/chartUpdated`）保留但不生成。
- 格式转换的 `PEC` 分支不完整。
- `extra.json` 的 `videos` 字段解析但渲染器不使用。

## Gameplay visuals (Phi-TKC alignment)

- Notes, holds, hit effects and the block-area material now use Phi-TKC's
  default `nomo` pack and its constants (note width `0.13175016`, hold atlas
  `[50, 50]`, hit-effect atlas `8x7`, duration 0.5 s, scale 0.9).
- The block-area (noise zone) material is a Metal **approximation**: fill, edge
  and glow are derived analytically from each rectangle's signed distance,
  while the reference rasterises a CPU mask grid with six dilation passes.
  Colours, opacity, displacement and ready-shine constants match; the exact
  mask silhouette does not. Touch blocking (`BlockTouch`) follows the official
  even-odd rule with the 0.05 inset and is unit tested.
- The touch-shine term of the block material is not implemented.
- `holdKeepHead`, `holdRepeat` and `holdCompact` are parsed from `info.yml` but
  only `holdCompact`-less behaviour is implemented.
- RPE Next noise layers (`noiseAreaLayers`) are parsed and preserved but their
  custom GLSL skins are not executed.
