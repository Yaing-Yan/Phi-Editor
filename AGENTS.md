# AGENTS.md

## 产品理念

- **友好**：用户不需要理解 JSON、坐标、缓动公式、FloorPosition 就能制谱。
- **强大**：专业用户可编辑全部已确认的字段与行为。
- **准确**：编辑器预览、试玩与导出来自同一份运行时求值。

## 必须遵守

1. 格式行为必须有资料依据（`docs/REFERENCE_INDEX.md`）；资料未说明的标记"未验证"，不凭空实现。
2. 不静默丢弃未知字段；编辑命令遇到未知字段返回错误。
3. 预览/时间轴/试玩/沉浸编辑/检查必须共用 `phi_core::snapshot` 的求值。
4. 播放时间来自音频时钟或 host 时钟，不用 UI Timer 或帧计数驱动谱面时间。
5. 修改格式语义前先更新 `docs/FORMAT_CONFLICTS.md` 与测试。
6. 不把测试音乐、曲绘、谱面、视频打包进应用。
7. 完成度按 `docs/FEATURE_MATRIX.json` 记录，状态只能取：NOT_STARTED / IMPLEMENTING / PARTIAL / IMPLEMENTED / VERIFIED / UNVERIFIED / BLOCKED / NOT_APPLICABLE。

## 工作区结构

```text
Core/     Rust（model, parse, runtime, snapshot, edit, export, check, pec, effect, respack, ffi, time, tween, math）
Editor/   Swift 纯逻辑（EditorCore）
App/      iPadOS 应用
Tests/    Swift 测试
Scripts/  build-core / build-ipa / package-ipa / verify-ipa / test-all
docs/     规格与记录
```

## 构建 / 测试

```bash
cargo test
PHI_SAMPLES_DIR=/path Scripts/test-all.sh
Scripts/build-core.sh ios|linux
Scripts/build-ipa.sh            # macOS Xcode 或 PHI_USE_XTOOL=1
Scripts/verify-ipa.sh <ipa>
```

Linux 上的 Swift 工具链：`source Scripts/env.sh`。

## 资料

`Phira Documents.html`、`Phi-TKC-render-lib/prpr`、`ReChigros`、`Phi-TKC`、`resource/`、`output/`、根目录 `DesultorySignals.technoplanet-AT.pez`。

## 已知冲突

见 `docs/FORMAT_CONFLICTS.md`（bpmfactor、rotateWithFather、Official 旋转符号、RPE yOffset、shader 默认值、PEC offset/坐标、Official 最后速度段、HEIGHT_RATIO、info.txt、文件名）。

## 禁止

- 虚构字段 / 事件 / 版本 / 缓动编号 / 坐标换算 / shader 参数。
- 用扩展冒充原生能力。
- 未运行测试就宣称通过。
- 未在设备上测量就宣称性能达标。
- 把 `.pez` 扩展名当格式判断依据。
