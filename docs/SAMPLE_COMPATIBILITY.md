# 样本兼容性

18 个容器全部为 ZIP；16 个 Official、2 个 RPE。

| 文件 | 格式 | 判定线 | 音符 | blockAreaList | extra.json |
|---|---|---|---|---|---|
| DesultorySignals.technoplanet-AT.pez | Official | 24 | 2026 | 否 | 否 |
| resource/…AT21-2027.pez | Official | 16 | 2027 | 是（36） | 否 |
| resource/…SP.pez（雪降り） | Official | 24 | 2500 | 否 | 否 |
| resource/…月詠… | Official | 14 | 938 | 否 | 否 |
| resource/…AboutTheUniverse… | Official | 24 | 595 | 否 | 否 |
| resource/…ChronosCollapse… | Official | 23 | 1500 | 否 | 否 |
| resource/…EXOPLANETARY… | RPE | 45 | 2121 | 否（RPE Next 噪域？） | 否 |
| resource/…Message… | Official | 24 | 600 | 是（15） | 否 |
| resource/…Petrichor… | Official | 24 | 1436 | 是（36） | 否 |
| resource/…Retribution… | Official | 24 | 1502 | 否 | 否 |
| resource/…Rrharil… | Official | 24 | 1300 | 否 | 否 |
| resource/…TrueHome… | Official | 24 | 1142 | 是（23） | 否 |
| resource/…ハテ… | Official | 66 | 1397 | 是（14355） | 否 |
| output/…AT21.zip | Official | 30 | 4096 | 是（581） | 是 |
| output/…AT21-Anomaly.pez | Official | 30 | 4096 | 是（581） | 是 |
| output/…AT21-Anomaly-v2.pez | Official | 30 | 4096 | 是（581） | 是 |
| output/…AT21-Anomaly-v3.zip | Official | 30 | 4096 | 是（581） | 是 |
| output/Introduction (Desultory Signals).pez | RPE | 51 | 707 | RPE Next 噪域 | 否 |

所有样本通过：解析、求值、序列化、重解析、单对象编辑隔离、检查（0 error）。

注意：

- 所有样本的元数据都是 `info.txt`，没有 `info.yml`。
- 谱面文件名不是 `chart.json`，而是曲名。
- 3 个 Anomaly 样本带 `extra.json`（`bpm` + `effects`，引用 `/shaders/afterimage.glsl` 与 `/shaders/isolate.glsl`）；没有 `videos`。
