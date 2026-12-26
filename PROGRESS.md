# 进度

更新时间：2026-12-26

## 已完成（有验证）

- [x] 资料审计：HTML 教程、prpr、ReChigros、Phi-TKC、18 个真实样本（`docs/_AUDIT_*.md`）
- [x] Rust 核心：模型 / 解析 / 时间 / 缓动 / 运行时 / 快照 / 编辑 / 导出 / 检查 / PEC / 特效 / 资源包 / C ABI
- [x] Rust 测试：65 单元 + 35 集成通过；18 样本回归通过
- [x] iOS arm64 静态库 `libphi_core.a` 构建成功
- [x] Swift 逻辑层：会话、模型、时间轴、判定、沉浸录入
- [x] Swift 测试：31 项在 Linux 通过（含 C ABI 往返）
- [x] Linux 上安装 Swift 6.4.4 工具链（`.toolchain/`，ncurses 符号链接）
- [x] 应用源码：SwiftUI 工作区、Metal 渲染器、AVFoundation 音频、试玩、沉浸编辑、属性面板
- [x] `xtool.yml`、`project.yml`（XcodeGen）、`Info.plist`、应用图标
- [x] 脚本：build-core / build-ipa / package-ipa / verify-ipa / test-all
- [x] GitHub Actions 工作流（Rust 测试、Swift 测试、macOS 构建 IPA、校验、上传）
- [x] IPA 校验脚本用合成夹具验证（arm64 通过；x86_64、minOS 16、缺 Info.plist 被拒绝）
- [x] 应用源码语法检查通过（`swiftc -frontend -parse`），未做类型检查
- [x] 文档集（README、AGENTS、本文件、TASKS、ARCHITECTURE、DECISIONS、FORMAT_SPEC、FORMAT_CONFLICTS、FEATURE_MATRIX、KNOWN_LIMITATIONS、TEST_REPORT、SAMPLE_COMPATIBILITY、RUNTIME_BEHAVIOR、ASSET_MANIFEST）

## 未验证

- [x] 应用编译（Xcode 26 / Swift 6，CI 通过）
- [x] 未签名 IPA 构建与校验（GitHub Actions，run 51943426703）
- [ ] 应用在 iPad 7 上运行
- [ ] 试玩判定、音频同步、触摸延迟
- [ ] 视觉帧对比（yOffset、Official 旋转符号）
- [ ] 性能（60 FPS）
- [x] 工作流实际运行（公开仓库后 runner 可被调度）
- [x] 时间轴：波形轨道、音符/事件拖动（按住拖动、吸附、预览、单次撤销事务）
- [x] 预览区：拖动音符改变 X
- [x] 核心：incline/skew 快照、PEC timeline、直接打开 JSON/PEC 文件、批量编辑
- [x] 视频背景：AVPlayerLayer 图层、与谱面时钟同步、alpha/dim/scale（未在真机验证）
- [x] GIF：快照 `gif` 进度 + 渲染器按帧绘制（未在真机验证）
- [x] 内置 shader 后处理：10 个 GLSL 移植为 Metal、离屏乒乓（CI 编译验证，视觉未验证）
- [x] 多选：时间轴多选开关、框选、批量删除/复制/粘贴、选中高亮
- [x] OGG 播放：stb_vorbis 解码为临时 WAV（真实样本验证）
- [x] 新应用图标（用户提供的霓虹钻石徽章）
- [x] 准确性测试 26 项（缓动对照参考公式、BPM 积分、快照几何、Controls、未知字段、编辑校验、富字段往返、info.yml 往返、检查规则、真实样本不变量/幂等）
- [x] 修复 Hold 尾端坐标：`hold_end_x/y` 改为世界坐标（此前是局部坐标，判定线平移/旋转后 Hold 会画错）
- [x] 游玩视觉对齐 Phi-TKC：内置 `nomo` respack（click/drag/flick/hold/hit_fx）、Hold 图集头尾、打击特效、Saira 字体
- [x] 噪域：补齐 RPE Next 移动/旋转/缩放轨道与 ready 闪烁、Metal 噪域材质、官方 even-odd 遮挡判定
- [x] 修复侧载 App 文件选择器无响应（UIKit 文档选择器 + asCopy）
- [x] 修复沉浸录入时间戳（uptime → 谱面时间）并加点击涟漪
- [x] 修复 RPE `visible` 判定：alpha 已含 visibleTime 窗口，去掉重复的绝对时间比较
- [x] 修复 `visibleTime` 语义：提前可见秒数（此前误当绝对时间且不看当前时间）
- [x] Swift `TempoMap` 与核心交叉验证测试

## 下一步

1. 在 GitHub Actions 上首次运行工作流，修复 XcodeGen / xcodebuild 问题。
2. 在真机上运行，收集崩溃与性能数据。
3. 按 `KNOWN_LIMITATIONS.md` 补缺口（shader 渲染、OGG、自动保存、时间轴交互）。

## 环境限制

- 本机 Linux，无 Xcode / iOS SDK。
- Apple ID 无开发者下载资格；`xtool auth` 因 `gsa.apple.com` 不可达而超时。
