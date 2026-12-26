# 资源清单

## 仓库内资源

| 路径 | 来源 | 许可 |
|---|---|---|
| `Core/shaders/*.glsl`（10 个） | Phi-TKC-render-lib `prpr/src/core/shaders` | GPL-3.0-only，见 THIRD_PARTY_NOTICES.md |
| `App/Resources/AppIcon.png`、`Assets.xcassets` | 用户提供的「ネオン4Pダイヤモンドエンブレム」裁剪为 1024×1024、深色底、无 alpha | 由用户提供 |

不包含任何测试音乐、曲绘、谱面或视频。

## 运行时生成

- 音符纹理（tap/drag/flick/hold）与判定线纹理由 `ChartRenderer` 程序生成。

## 谱面包内资源

由 `parse_package` 原样读入并保留：`info.*`、谱面 JSON/PEC、`extra.json`、音频、图片、视频、着色器。保存时保留除 `info.yml`/`chart.json`/`extra.json` 以外的所有条目。
