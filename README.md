# Phi-Editor

> 友好，是让用户不需要理解底层复杂性，也能创造复杂的作品。
>
> 强大，是让理解底层复杂性的用户，也不会被编辑器限制。
>
> 准确，是让用户在编辑器中看到的、实际试玩的和最终导出的结果尽可能一致。

一个面向 iPad 的 Phira / Phigros 谱面编辑器：Rust 谱面核心 + SwiftUI / Metal / AVFoundation 应用。

## 当前状态（诚实记录）

| 层 | 状态 | 验证 |
|---|---|---|
| Rust 谱面核心（解析 / 求值 / 快照 / 编辑 / C ABI） | 已实现 | `cargo test` 65 项通过；18 个真实谱面包回归通过（导入→求值→序列化→重解析一致；单对象修改不影响其余内容） |
| Swift 逻辑层（会话、时间轴、判定、沉浸录入） | 已实现 | `swift test` 31 项在 Linux 上通过（含通过 C ABI 的往返） |
| iPadOS 应用（SwiftUI + Metal + AVFoundation） | 已编写并通过 Xcode 26 编译 | CI 构建成功（`Build the app`），**未在真机或模拟器运行** |
| 未签名 IPA | 由 GitHub Actions 构建 | **已验证**：run 51943426703 产出 `Phi-Editor-unsigned.ipa`（arm64、iOS 17.0、含图标），本机二次校验通过 |

未验证的内容一律在 [docs/KNOWN_LIMITATIONS.md](docs/KNOWN_LIMITATIONS.md) 与 [PROGRESS.md](PROGRESS.md) 中列出。

## 目录

```text
Phi-Editor/
├── Core/            Rust 谱面核心（phi_core crate、CLI、C 头文件、内嵌 shader）
├── Editor/          Swift 纯逻辑层（EditorCore）
├── App/             iPadOS 应用（SwiftUI / Metal / AVFoundation / 资源 / Info.plist）
├── Tests/           Swift 测试
├── Scripts/         构建与验证脚本
├── docs/            格式规格、冲突、矩阵、架构、测试报告
├── .github/workflows/build-ipa.yml
├── Package.swift    xtool / SwiftPM 工程
├── project.yml      XcodeGen 工程（CI 用）
└── xtool.yml        xtool 配置
```

## 构建

### 1. 谱面核心

```bash
Scripts/build-core.sh ios     # Core/lib/ios/libphi_core.a（aarch64-apple-ios）
Scripts/build-core.sh linux   # Core/lib/linux/libphi_core.a（测试用）
cargo test
```

### 2. 未签名 IPA

**GitHub Actions（推荐，不依赖本机 Apple 账户）**：推送后运行 `Build unsigned IPA` 工作流，产物为 `Phi-Editor-unsigned-ipa` Artifact。

**本机**：

```bash
# macOS + Xcode
brew install xcodegen
Scripts/build-ipa.sh

# Linux + xtool（需要 Darwin SDK：`xtool setup` 登录，或 `xtool sdk install Xcode.xip --slim`）
PHI_USE_XTOOL=1 Scripts/build-ipa.sh
```

`Scripts/build-ipa.sh` 会依次执行：Rust 交叉编译 → 构建应用 → 打包 `Payload/Phi-Editor.app` → 调用 `Scripts/verify-ipa.sh` 校验（ZIP 完整性、Info.plist、可执行文件存在、arm64 设备二进制、最低系统 ≥ 17.0、横屏声明）。

### 3. 测试

```bash
Scripts/test-all.sh
PHI_SAMPLES_DIR=/path/to/samples Scripts/test-all.sh   # 额外跑真实谱面回归
```

## 使用

操作说明见 [docs/USER_GUIDE.md](docs/USER_GUIDE.md)：导入/新建、编辑、时间轴、试玩、沉浸编辑、音频、特效、备份、转换、检查与快捷键。

## 许可证

代码以 MIT 许可发布，见 [LICENSE](LICENSE)。内嵌的 10 个内置 shader 来自 GPL-3.0 的 Phi-TKC-render-lib，单独声明，见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。项目不打包任何测试音乐、曲绘、谱面或视频。
