# 任务清单

## 已完成

- 资料审计与索引
- Rust 核心全部模块与测试
- 真实样本回归
- Swift 逻辑层与测试
- 应用源码、资源、构建脚本
- CI 工作流
- 文档集

## 待办（按优先级）

- [ ] 首次运行 CI 工作流并修复构建问题
- [x] 修复自签名侧载下 `fileImporter` 点文件无反应（改用 UIDocumentPickerViewController asCopy）
- [x] 修复沉浸录入音符不可见（触摸 uptime 时间戳被当成谱面时间）并加点击涟漪反馈
- [ ] 真机安装（自行签名）与崩溃收集
- [ ] 自定义 shader 渲染（10 个内置 shader 已移植为 Metal 后处理）
- [x] GIF 渲染（isGif 判定线按 gifEvents 进度取帧；未在真机验证）
- [ ] 文字事件在 Metal 中的渲染（当前为 SwiftUI 叠加层）
- [x] OGG 解码（stb_vorbis，真实样本验证：2ch 44.1kHz 139.68s）
- [x] 自动保存 / 备份 / 恢复（BackupStore + 30s 自动保存 + 项目右键恢复）
- [ ] 时间轴：框选（多选、批量删除/复制/粘贴已实现）
- [ ] 预览区：拉伸 Hold、画布缩放（音符 X 拖动已实现）
- [x] Official 音符编辑（tick 转换、正面/背面切换、类型映射）
- [x] 复制 / 粘贴 / 再制（⌘C / ⌘V）与沉浸输入校准 UI
- [ ] 噪域画布绘制
- [x] Hold 松手判定（HoldJudge + PlayView 按住/松手状态）
- [ ] 视觉对比与性能测量
- [x] PEC ↔ RPE / Official 转换（有单元测试；未用真实 PEC 样本验证）
