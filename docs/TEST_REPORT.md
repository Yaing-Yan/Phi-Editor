# 测试报告

记录时间：2026-12-26（本机 Linux x86_64，无 iOS SDK）。

## 已执行

### Rust

```text
cargo test（PHI_SAMPLES_DIR=/home/yanshangxuan/Desultory）
  phi-core 单元测试:        76 passed
  accuracy 集成测试:        26 passed（含真实样本：数值有限、alpha 范围、序列化幂等）
  format_behavior 集成测试: 35 passed
  sample_regression:         2 passed
```

`PHI_SAMPLES_DIR=/home/yanshangxuan/Desultory cargo test --test sample_regression`：

```text
sample regression: 18 files parsed, 10 with blockAreaList, 3 with extra.json,
3 with unknown fields, 125 findings (0 errors)
```

每个样本执行：导入 → 求值（快照）→ 序列化 → 重解析 → 逐字段比较一致；再修改单个音符并确认其余内容不变。

### Swift

```text
swift test（Linux，Swift 6.4.4）
  EditorCoreTests: 38 passed
```

其中 `CrossLanguageTests` 用核心的 `time` 命令对照 Swift `TempoMap`（多 BPM 分段积分与往返）。

覆盖：TempoMap、SnapGrid、TimelineViewport、BeatTriple、JudgeEngine、ScoreState、AutoPlay、ImmersiveRecorder（A01–A15）、ChartSession 经 C ABI 的往返与撤销/重做、保存/重开、格式转换计划、检查。

### iOS 构建（GitHub Actions，macos-15）

```text
Build unsigned IPA — success（run 51943426703）
  Rust core tests (Linux): success
  Swift logic tests (Linux): success
  Build Phi-Editor-unsigned.ipa: success
    note: minimum iOS: 17.0
    note: bundled dylibs: 0
    OK: Phi-Editor-unsigned.ipa is a valid unsigned device IPA
```

最近一次构建：run 51949458319（视频背景 + GIF），`OK: valid unsigned device IPA`。

产物在本机重新校验通过：`Payload/PhiEditor.app`，`PhiEditor` 为 arm64 Mach-O（5.27 MB），
`Info.plist` 含 `CFBundleIdentifier=com.phieditor.app`、横屏方向、`MinimumOSVersion=17.0`，
含 `Assets.car` 与 iPad 图标（76×76@2x）。

**未执行**：真机或模拟器运行、视觉帧对比、性能测量。

## 未执行

- `xcodebuild` / xtool 构建应用
- 真机或模拟器运行
- 视觉帧对比
- 性能测量

## 已知问题

- 示例回归中 RPE 样本产生 100 条 warning（85 条 duplicate-note、15 条 easing-fallback），与样本本身有关，非错误。

## 附加验证

- `Scripts/verify-ipa.sh` 用合成的 IPA 夹具验证：
  - arm64 + minos 17.0 → `OK`
  - x86_64 可执行文件 → `FAIL: executable is not arm64`（识别为模拟器构建）
  - minos 16.0 → `FAIL: minimum iOS 16.0 is below the required 17.0`
  - 缺少 Info.plist → `FAIL: Info.plist missing`
- `Core/lib/ios/libphi_core.a` 重新构建后导出 `_phi_call` / `_phi_free` / `_phi_version` 三个 C 符号。
- `.github/workflows/build-ipa.yml`、`project.yml`、`xtool.yml` 通过 YAML 解析检查。
- `App/PhiEditor/**/*.swift` 通过 `swiftc -frontend -parse` 语法检查（**未做类型检查**，因为本机没有 SwiftUI/UIKit）。
