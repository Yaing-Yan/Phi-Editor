# 架构

```text
SwiftUI / UIKit / Metal / AVFoundation
                │  (C ABI: phi_call / phi_free)
        EditorCore (Swift, 纯逻辑，可 Linux 测试)
                │
        phi_core (Rust, 静态库)
   ┌────────────┼────────────┬──────────────┐
 parse/model   runtime/snapshot   edit/export   check/pec/effect
```

## 单一事实来源

- 文档模型、求值、快照、编辑、序列化、检查都在 Rust 中。Swift 不复制谱面数据，只持有一次求值得到的 `Snapshot` 与瞬时的编辑器状态（选中、播放头、缩放）。
- 编辑器预览、时间轴、试玩、AutoPlay、沉浸编辑全部调用同一个 `snapshot_windowed`，因此同一 (谱面, 时间, 宽高比) 必然得到同一状态。

## 坐标

快照使用**谱面空间**：`x, y ∈ [-1, 1]`，屏幕映射
`screen_x = (x+1)/2*W`、`screen_y = (1 - (y*aspect+1)/2)*H`，`aspect = W/H`。
渲染器负责乘以 aspect，快照不随窗口尺寸失效。

- RPE：`x = positionX / 675`；`y = (floor(t_note) - floor(t)) * speed + yOffset*2/900*speed`；`floor = ∫speed dt * 10/45/0.83175`。
- Official：`x = positionX * 2*9/160`；`y = (floor_note - floor_line) * speed`；`floor` 按 `60/32/bpm` 的 tick 积分，最后一段按秒线性。
- PEC：音符 X 为编辑器坐标 `x/1024`；事件坐标为文件坐标 `x/2048*2-1`。

## 时间

- `Triple` 精确表示 RPE 拍；`BpmList` 分段积分；`TempoMap`（Swift）是只读镜像，供时间轴布局。
- 播放时钟：试玩用 AVFoundation 渲染时钟（`playerTime.sampleTime / sampleRate`）；编辑器预览在未加载音频时用 host 时钟；**不使用 UI Timer 或帧计数驱动正式谱面时间**。

## 编辑与撤销

- `edit.rs` 提供命令式编辑（set/add/delete + batch），每个命令对未知字段返回错误而非静默丢弃。
- 撤销栈保存文档快照（上限 96 MB / 200 步）；一次拖拽对应一个事务（由调用方合并命令）。

## 性能相关

- 快照只序列化播放头附近窗口内的音符（`from`/`to`）。
- 时间轴数据由 `timeline` 命令单独提供，不含纹理。
- 渲染器每帧只重建顶点缓冲，纹理缓存按名复用。

## 应用层

- `AppModel`：会话、音频、播放头、选中、快照、设置。
- `ChartRenderer`：CPU 生成顶点 + 单管线纹理四边形；程序生成音符/判定线纹理。
- `AudioEngine`：AVAudioEngine + AVAudioPlayerNode + AVAudioUnitTimePitch；波形为峰值缓存。
- `PlayView`：全屏试玩，`JudgeEngine` 判定，`MultiTouchView` 处理多指。
- `ImmersiveView`：`ImmersiveRecorder` 录入，逐指独立，BPM 约束填充。
