# Phira 谱面文档审计报告（基于 `Phira Documents.html`）

> 审计对象：`/home/yanshangxuan/Desultory/Phira Documents.html`（离线 HTML 教程，285,350 字节）。
> 本报告只收录文档中**明确写明**的内容；文档未写明的一律标注 `NOT STATED`。
> 文档中实际的小节标题（HTML h2/h3）与题面编号略有差异，下文按文档原文标题，并标注对应编号。

---

## 0. 章节对应说明（文档实际标题）

| 题面编号 | 文档实际标题（h2/h3） |
| --- | --- |
| 3 谱面标准 / 3.1 谱面信息 | `Phira 谱面标准` → `谱面信息格式`（子节 `ChartInfo`） |
| 5 谱面文件格式 | `谱面文件格式` → `RPE 文档` / `PE 文档` / `Phigros Official 谱面文档` / `blockArea` / `扩展特性文档` / `解锁动画` |

---

## 1. 谱面标准 / 谱面信息（ChartInfo / info.yml）

文档原文：谱面信息存在两种变体 `ChartInfo` 和 `BriefChartInfo`；`ChartInfo` 采用 YAML 格式，谱面的 `info.yml` 文件即为 `ChartInfo` 的实例。

### 1.1 ChartInfo（info.yml）字段

| 中文名 | 字段名 | 必需 | 类型 | 默认值 | 单位 | 说明 |
| --- | --- | --- | --- | --- | --- | --- |
| 谱面 ID | `id` | 不必需 | i32 整数 | 空 | NOT STATED | 谱面唯一 ID，与服务器一致；Phira 据此判断是否需要更新谱面；本地谱面该项为空 |
| 上传者 ID | `uploader` | 不必需 | i32 整数 | 空 | NOT STATED | 上传者唯一 ID，与服务器一致，用于显示在线谱面上传者；本地谱面该项为空 |
| 谱面名称 | `name` | 必需 | String 字符串 | `UK` | NOT STATED | 谱面名称 |
| 难度 | `difficulty` | 必需 | f32 浮点数 | `10.0` | NOT STATED | 谱面难度 |
| 难度等级 | `level` | 必需 | String 字符串 | `UK Lv.10` | NOT STATED | 游玩时屏幕右下角显示的难度等级 |
| 谱面作者 | `charter` | 必需 | String 字符串 | `UK` | NOT STATED | 谱面作者 |
| 音乐作者 | `composer` | 必需 | String 字符串 | `UK` | NOT STATED | 音乐作者 |
| 插图作者 | `illustrator` | 必需 | String 字符串 | `UK` | NOT STATED | 谱面插图作者 |
| 谱面文件名 | `chart` | 必需 | String 字符串 | `chart.json` | NOT STATED | 谱面文件名；RPE 通常为 `chart.json`，PE 通常为 `xxx.pec` |
| 谱面格式 | `format` | 不必需 | ChartFormat 枚举 | 空 | NOT STATED | 谱面格式，不应当手动填写，由 Phira 客户端自动识别并写入 |
| 音乐文件名 | `music` | 必需 | String 字符串 | `song.mp3` | NOT STATED | 音乐文件名 |
| 插图文件名 | `illustration` | 必需 | String 字符串 | `background.png` | NOT STATED | 插图文件名 |
| 解锁视频 | `unlockVideo` | 不必需 | String 字符串 | 空 | NOT STATED | 解锁该谱面的视频文件名 |
| 预览开始时间 | `previewStart` | 必需 | f32 浮点数 | `0.0` | 秒 | 音乐预览开始的时间（秒） |
| 预览结束时间 | `previewEnd` | 不必需 | f32 浮点数 | 空 | 秒 | 音乐预览结束的时间（秒）；留空视为预览开始时间后 `15.0` 秒，超出结尾则截断 |
| 纵横比 | `aspectRatio` | 必需 | f32 浮点数 | `16.0 / 9.0` | NOT STATED | 谱面显示纵横比（设备纵横比大于该值时保持该比例，小于时拉伸填满屏幕；来源 TBD） |
| 背景暗化程度 | `backgroundDim` | 必需 | f32 浮点数 | `0.6` | NOT STATED | 背景上方矩形的不透明度 |
| 判定线长度 | `lineLength` | 必需 | f32 浮点数 | `6.0` | NOT STATED（原文「单位待补充」） | 谱面中线条长度 |
| 谱面延迟 | `offset` | 必需 | f32 浮点数 | `0.0` | 秒 | 谱面相对音乐的时间延迟（秒）；为正时：若音乐同时开始，则谱面开始更晚；若谱面同时开始，则音乐开始更早 |
| 提示 | `tip` | 不必需 | String 字符串 | 空 | NOT STATED | 不写会“塞一条别的” |
| 标签 | `tags` | 必需 | String 字符串数组 | 空 | NOT STATED | 用于分类和搜索，相关文档待补充 |
| 简介 | `intro` | 必需 | String 字符串 | 空 | NOT STATED | 谱面简介 |
| 长条选项 | `holdPartialCover` | 必需 | bool 布尔值 | `false` | NOT STATED | Hold 音符遮罩位置：`true` 为尾部，否则为头部 |
| 创建时间 | `created` | 不必需 | DateTime\<Utc\> 可选的 UTC 时间 | 空 | NOT STATED | 不应手动填写，由客户端写入 |
| 更新时间 | `updated` | 不必需 | DateTime\<Utc\> 可选的 UTC 时间 | 空 | NOT STATED | 本地谱面最近一次更新时间，客户端写入 |
| 谱面更新时间 | `chartUpdated` | 不必需 | DateTime\<Utc\> 可选的 UTC 时间 | 空 | NOT STATED | 云端谱面最近一次更新时间，客户端写入，用于判断更新 |

### 1.2 BriefChartInfo
文档仅写明：`BriefChartInfo` 是 `ChartInfo` 的简化版本，用于不需要详细信息的场景；**主要字段：TBD**（未列出）。

---

## 2. 谱面文件格式

文档总述：目前支持 `RPE`、`PEC`、`PBC`（文档待完善）三种格式；格式推断通过 `info.yml` 的 `format` 字段进行，若为空则通过文件内容推断。注意：**忽略谱面文件的后缀名**。

### 2.1 RPE

#### 2.1.1 谱面根目录结构（根字段）

- `BPMList`：`JsonArray`，包含若干个 `JsonObject`。
  - `bpm`：`float`，BPM值。
  - `startTime`：`beat`，BPM开始时间。
- `META`：`JsonObject`，字段见下表。
- `chartTime`：`double`，时间单位**秒**，表示谱面编辑时长，**141** 版本加入；模拟器不需要本属性。
- `judgeLineGroup`：`string[]`，每一个 `string` 为一个判定线组；模拟器不需要本属性；实际行为待补充。
- `judgeLineList`：`JsonArray`，包含若干个 `JudgeLine`。
- `multiLineString`：`string`，多线编辑使用，以空格分割，每个数字代表一个判定线；可含 `:`（如 `1:20` 选中 1 到 20 号）；为 `all` 表示选中所有判定线（**RPE 1.6.4**）；模拟器不需要本属性。
- `multiScale`：`float`，用于缩放多线编辑页面的大小；模拟器不需要本属性。
- `timeTags`：`JsonArray`，包含若干 `JsonObject`，字段 `name`（`string`，标记名称，130）、`time`（`beat`，标记拍，130）；模拟器不需要本属性。
- `xybind`：`bool`，指示本谱面是否启用 XY 绑定；为 `true` 时每一个 `XEvent` 一定有一个对应同等长度的 `YEvent`；模拟器不需要本属性。

**META 字段表：**

| 字段名 | 类型 | 说明 | 加入版本 |
| --- | --- | --- | --- |
| `RPEVersion` | int | RPE版本，100~160 | - |
| `background` | string | 背景图片相对于谱面根目录路径 | - |
| `charter` | string | 谱师名义 | - |
| `composer` | string | 曲师 | - |
| `id` | string | 谱面ID，在RPE中用于识别谱面 | - |
| `illustration` | string | 曲绘画师 | 141 |
| `level` | string | 谱面等级 | - |
| `name` | string | 谱面名称 | - |
| `offset` | int | 音乐偏移，单位为**毫秒** | - |
| `song` | string | 音乐文件相对于谱面根目录路径 | - |

补充（原文）：`offset` 字段为负数时，音乐应在谱面开始前 `-offset` 毫秒时播放；为正数时，音乐应在谱面开始后 `offset` 毫秒时播放。`id` 在 RPE 自动生成时为 `long`，实际可篡改为任何字符，故存储为 `string`。`RPE 1.5.0 ~ RPE 1.6.0`（不含 1.6.0，含 Alpha）的 `RPEVersion` 保持为 `150`；`RPE 1.6.1` 的 `RPEVersion` 保持为 `160`。

#### 2.1.2 judgeLine（判定线）字段

| 字段名 | 类型 | 描述 | 默认值 | 加入版本 |
| --- | --- | --- | --- | --- |
| `Group` | int | 判定线所属组 | `0` | - |
| `Name` | string | 判定线名称 | `Untitled` | - |
| `Texture` | string | 判定线纹理，非默认值时为相对谱面根目录路径 | `line.png` | - |
| `anchor` | float[2] | 判定线纹理锚点 | `[ 0.5, 0.5 ]` | 142 |
| `eventLayers` | EventLayer[]? | 事件层级，默认至少一个，最多五个 | - | - |
| `extended` | JsonObject | 特殊事件层 | - | - |
| `father` | int | 父线索引，`-1` 表示无父线 | - | - |
| `isCover` | int | 是否遮罩 | `1` | - |
| `notes` | Note[] | 线上所有音符 | - | - |
| `numOfNotes` | int | 音符总数量（含 FakeNote，不含 Hold） | `0` | - |
| `zOrder` | int | 线 z 轴（图层），范围为 ±100（范围需要验证） | `0` | - |
| `attachUI` | string? | UI 绑定，无绑定时不存在本字段 | - | - |
| `isGif` | bool | 纹理是否为 GIF；为 `true` 时 `Texture` 为 GIF 文件 | `false` | 150 |
| `posControl` | JsonArray | 详见 Controls | - | - |
| `sizeControl` | JsonArray | 详见 Controls | - | - |
| `skewControl` | JsonArray | 详见 Controls | - | - |
| `yControl` | JsonArray | 详见 Controls | - | - |
| `alphaControl` | JsonArray | 详见 Controls | - | - |
| `bpmfactor` | float | BPM因子，此字段无法在 RPE 中编辑 | `1.0` | - |
| `rotateWithFather` | bool | 子线是否继承父线的旋转角度 | `true` | 163 |

补充原文：
- 若层级为空，在某个版本之前字段为 `null`，在某个版本及以后空层级无字段（当前已知至少在 **143** 版本时无字段）。
- 若某个层级中的某个事件不存在，则该事件字段不会出现；若所有层级都为空，`eventLayers` 字段不会出现。
- 判定线当前 BPM 为 `nowBpm / bpmfactor`，**而非** `nowBpm * bpmfactor`（见第 5 节）。
- 父线允许嵌套；父线是否影响子线旋转角度取决于 `rotateWithFather` 是否为 `true`；**若不存在此字段应视为 `false`（兼容 163 以前的版本）**。
- `isCover` 在 RPE 中为 `1` 时表示遮罩，其他值为不遮罩；遮罩时位于判定线背面的音符（若音符 `Above` 不为 1 则为正面）不会渲染，反之则渲染（除非已被打击，则不渲染）。

#### 2.1.3 Note（音符）字段

| 字段 | 类型 | 描述 | 默认值 | 加入版本 |
| --- | --- | --- | --- | --- |
| `above` | int | `1` 为从线正面下落，其他数字为从背面下落 | `1` | - |
| `alpha` | int | 音符不透明度，0 为完全透明，255 为完全不透明 | `255` | - |
| `endTime` | beat | 音符结束时间；若 `type` 为 2，此值为 Hold 结束时间，否则与 startTime 一致 | - | - |
| `startTime` | beat | 音符开始时间；若 `type` 为 2，此值为 Hold 开始时间，否则与 endTime 一致 | - | - |
| `isFake` | int | 音符真值，`1` 为假，其他数为真 | `0` | - |
| `positionX` | float | 音符相对于判定线中心点的 X 坐标 | - | - |
| `size` | float | 音符大小倍率 | `1.0` | - |
| `speed` | float | 流速倍率 | `1.0` | - |
| `type` | int | 音符类型，详见对照表 | - | - |
| `visibleTime` | float | 音符可见时间，单位为**秒** | `999999.0000` | - |
| `yOffset` | float | 音符 Y 轴偏移，正数向上、负数向下，同时偏移打击特效位置 | `0` | - |
| `hitsound` | string? | 自定义打击音文件相对谱面文件根目录路径 | - | 142 |
| `judgeArea` | float | 判定区域宽度倍率 | `1.0` | 170 |
| `tint或color` | int[3] | 音符颜色，格式 `[R, G, B]`，范围 0-255 | `[255, 255, 255]` | 170 |
| `tintHitEffects` | int[3]? | 音符打击特效颜色，格式 `[R, G, B]`，范围 0-255 | `[255, 255, 255]` | 170 |

**Note 类型对照：** `1` = Tap；`2` = Hold；`3` = Flick；`4` = Drag；Default = Tap。

#### 2.1.4 普通事件（Event）

RPE 共有**五种普通事件**：`moveXEvents`（X轴移动事件）、`moveYEvents`（Y轴移动事件）、`rotateEvents`（旋转事件）、`alphaEvents`（不透明度事件）、`speedEvents`（音符流速事件）。层级下字段均为 `JsonArray`，每个元素代表一个事件；某事件不存在时**无对应字段而非空数组**。

除流速事件外，每个普通事件字段（类型/默认值/加入版本）：

| 字段名 | 类型 | 描述 | 默认值 | 加入版本 |
| --- | --- | --- | --- | --- |
| `bezier` | int | 缓动是否为贝塞尔曲线，0 为不是，1 为是 | `0` | - |
| `bezierPoints` | float[4] | 贝塞尔曲线控制点，bezier 为 1 时生效 | `[ 0.0, 0.0, 0.0, 0.0 ]` | - |
| `easingLeft` | float | 缓动左边界位置，最小 0.0，最大 1.0 | `0.0` | - |
| `easingRight` | float | 缓动右边界位置，最小 0.0，最大 1.0 | `1.0` | - |
| `easingType` | int | 缓动类型，详见 extend | `1` | - |
| `linkgroup` | int | - | - | - |
| `start` | float | 事件开始时数值 | - | - |
| `startTime` | beat | 事件开始时间 | - | - |
| `end` | float | 事件结束时数值 | - | - |
| `endTime` | beat | 事件结束时间 | - | - |

- 坐标系锚点位于屏幕中心，X 轴范围 `-675 ~ 675`，Y 轴范围 `-450 ~ 450`。
- Alpha 不透明度事件正常范围 `0 ~ 255`；Alpha 为负数时会隐藏判定线及该线上所有 Note（作者 cmdysj 称此为废弃的非法功能，但仍有效）。
- 速度事件只有 `startTime`、`endTime`、`start`、`end`、`linkgroup` 字段；162 版本起支持所有缓动字段，但仍不支持贝塞尔曲线缓动（无 `bezier`/`bezierPoints`）。
- 速度事件原文：缓动不为 1 时，实际速度变化与缓动导函数形状相同，floorPosition 变化遵循缓动曲线；为兼容性，缓动为 1 保持原含义不变，即缓动 `1` 和缓动 `5` 都代表二次型的 floorPosition 变化。RPE 1.7.0 速度事件缓动回归最原始逻辑，使用缓动函数缓动速度数值，效果有待考证。
- 音符流速事件**不支持缓动**（只有线性变化）；流速为负数时音符向上飞。

#### 2.1.5 特殊事件（extended，故事板，事件编辑第五层）

除 `inclineEvents` 外，未使用的其它事件无对应字段。字段均与普通事件一致（`bezier`/`bezierPoints`/`easingLeft`/`easingRight`/`easingType`/`linkgroup`/`startTime`/`endTime`），各事件特有字段：

| 事件 | 特有字段 | 说明 |
| --- | --- | --- |
| `colorEvents` | `start`：`int[3]`（开始颜色 RGB，0–255）；`end`：`int[3]`（结束颜色 RGB，0–255） | 控制判定线或纹理颜色 |
| `scaleXEvents` | `start`：`float`（开始缩放，默认 `1`）；`end`：`float`（结束缩放，默认 `1`） | 判定线/纹理/文字宽度缩放 |
| `scaleYEvents` | `start`：`float`（开始缩放，默认 `1`）；`end`：`float`（结束缩放，默认 `1`） | 高度缩放 |
| `textEvents` | `start`：`string`；`end`：`string`；`font`：`string`（默认看下方解释） | 文字显示；含 `%P%` 时数字随缓动动态变化；从 **152** 起 font 为 cmdysj 默认字体时无该字段，之前默认存在且为 cmdysj；从 **153** 起支持 `\n` |
| `paintEvents` | `start`：`float`（开始画笔大小，默认 `0`）；`end`：`float`（结束画笔大小，默认 `0`）；**143 版本被 shader 编辑取代**，无法编辑 | 画笔事件，行为待补充 |
| `gifEvents` | `start`：`float`（GIF 播放进度）；`end`：`float`（GIF 播放进度） | 控制 GIF 播放进度；GIF 第一帧 0.0、最后一帧 1.0；超过 15MB 的 GIF 会弹出解码失败 |
| `inclineEvents` | 开始/结束数值为判定线 Z 轴倾斜角度；**无法在 RPE 中编辑**，默认在 `extended` 下留一个垫底事件 | 倾斜事件，疑似已弃用，行为待补充 |

#### 2.1.6 attachUI（值对应）

| 值 | 对应 UI 元素 | RPE 设置中对应数字 | 锚点 | 注 |
| --- | --- | --- | --- | --- |
| `pause` | 暂停按钮 | 1 | 左上角 | - |
| `combonumber` | 连击数 | 2 | 中心 | 绑定后透明度受 Alpha 事件影响；默认连击 ≥ 3 才显示 |
| `combo` | 连击数下的 combo 文字 | 3 | 中心 | 同上 |
| `score` | 分数 | 4 | 右上角 | - |
| `bar` | 进度条 | 5 | 左侧中心 | RPE 1.4.0 及以前绑定曲名左侧白色竖条 |
| `name` | 谱面名称 | 6 | 左下角 | - |
| `level` | 谱面等级 | 7 | 右下角 | - |

绑定后判定线自动隐藏，UI 可如子线般操作（可操作角度和透明度），判定线实际位置不变。

#### 2.1.7 anchor

`anchor` 是 RPE 独有特性，用于设置判定线锚点，为文字事件服务；`float[2]`，对应材质 x、y。`x` 默认 `0.5`（中心），`1` 向左移、`0` 向右移；`y` 默认 `0.5`（中心），`1` 向下移、`0` 向上移。可影响自定义纹理位置。

#### 2.1.8 Texture

修改 `Texture` 后判定线颜色不再受 AP/FC 判定线颜色指示影响；不使用 `scaleXEvents`/`scaleYEvents` 时默认缩放为 `1`；纹理显示方式为**每个像素对应一个 RPE 坐标系单位，忽略宽高比**；GIF 纹理受 `gifEvents` 影响（150 版本起）。

#### 2.1.9 Controls（关键帧控制）

| 控制 | 字段（类型/默认值） | 说明 |
| --- | --- | --- |
| Alpha Control | `easing`：int，到下一关键帧的缓动类型；`alpha`：float，note 不透明度，默认 `1.0`；`x`：float，note 与判定线的纵向距离 | 与 note 的 `alpha` 字段结合使用，混合公式 `noteAlpha = noteAlpha * nowAlpha`（先从 0~255 转 0~1 再计算） |
| Size Control | `easing`：int，默认 `1`；`size`：float，note 大小倍率，默认 `1.0`；`x`：float，纵向距离 | 真正控制 note 大小（非仅宽度）；与宽度字段不冲突；**无法影响 Hold 类型 note 大小** |
| pos Control（X Control） | `easing`：int，默认 `1`；`pos`：float，note 的 `positionX` 参数倍率；`x`：float，纵向距离 | 动态控制 `positionX` 倍率；**不能控制 Hold 类型 note** |
| y Control | `easing`：int，默认 `1`；`y`：float（待补充）；`x`：float，纵向距离 | 行为描述待补充 |
| Skew Control | `easing`：int，默认 `1`；`skew`：float（待补充）；`x`：float，纵向距离 | **对 Hold 类型 note 无效**；行为描述待补充 |

### 2.2 PEC

- PEC（PhiEditer Chart）是纯文本谱面格式，不使用 json 等常见格式，需手动编写序列化/反序列化代码；此格式已停止更新。
- **基本信息**：PEC 最大只能有 **30 条判定线**；PhiEditer **不支持 XY 分离**；PEC 不保存谱面元信息（曲名、谱师等）。
- **坐标系**：
  - 编辑器中：屏幕中心为 `0,0`；左下角 X `-1024`、Y `-700`；右上角 X `1024`、Y `700`；角度**逆时针为正，顺时针为负**。
  - 实际文件中：屏幕中心为 `1024,700`；左下角 X `0`、Y `0`；右上角 X `2048`、Y `1400`；角度**顺时针为正，逆时针为负**。
- **谱面偏移（offset）**：PEC **第一行**为谱面的 `offset`，单位**毫秒**，是整数。原文：「虽然是毫秒，但是实际计算时，请减去 175，为什么？我也不清楚，总之此数值始终偏移 175 毫秒。」（即实际使用 `offset − 175`）
- **BPM 列表**：起始为 `bp` 的行为 BPM 列表行。示例 `bp 0.000 180.000` 表示在 `0.000` 拍处 BPM 为 `180.000`。
- **瞬时事件**（在所属拍将判定线对应数值立即设为该值）：

| 指令 | 格式 | 含义 |
| --- | --- | --- |
| `cv` | `cv 所属判定线号 所属拍 值` | 速度事件瞬时事件；速度事件**不支持缓动** |
| `cp` | `cp 所属判定线号 所属拍 X坐标 Y坐标` | 移动事件瞬时事件 |
| `cd` | `cd 所属判定线号 所属拍 旋转角度` | 旋转事件瞬时事件 |
| `ca` | `ca 所属判定线号 所属拍 不透明度` | 不透明度事件瞬时事件 |

- **缓动事件**（开始时间时以当前数值为起点，用指定缓动函数缓动到终点）：

| 指令 | 格式 | 含义 |
| --- | --- | --- |
| `cm` | `cm 所属判定线号 起始拍 结束拍 终点X坐标 终点Y坐标 缓动类型` | 移动事件缓动事件 |
| `cr` | `cr 所属判定线号 起始拍 结束拍 终点旋转角度 缓动类型` | 旋转事件缓动事件 |
| `cf` | `cf 所属判定线号 起始拍 结束拍 终点不透明度` | 不透明度事件缓动事件；**不支持缓动类型，变化始终线性** |

缓动类型编号对照与 RPE **一致**，请参考对照表（见第 3 节）。
- **其它说明**：速度值为 `float`，默认 `10.000`；透明度值为 `int`，`0` 完全透明、`255` 完全不透明、`-1` 隐藏判定线上所有音符。
- **音符**：`n` 开头行为音符行，`n` 后数字代表类型（`1` Tap、`2` Hold、`3` Flick、`4` Drag）。除 `n2` 外格式：`n类型 所属判定线 打击拍 X坐标 是否从下方下落 是否为假note`，后跟 `# 速度倍率`、`& 宽度倍率`。`n2`（Hold）格式：`n2 所属判定线 开始拍 结束拍 X坐标 是否从下方下落 是否为假note`，后跟 `# 速度倍率`、`& 宽度倍率`。「是否从下方下落」为 `2` 时从下方下落，为 `1` 时从上方下落；「是否为假note」为 `1` 时为假 note。
- **默认速度**：速度值默认 `10.000`（float）。

### 2.3 Phigros Official 谱面格式

**时间单位**：所有时间单位均为 **128 分音符**，即 `60 / 32 / bpm`，文档简写为 `1.875 / bpm`（即 `secondsPerTick = 60 / 32 / bpm = 1.875 / bpm`）。

#### 2.3.1 谱面根目录结构

- `formatVersion`：`int`，影响判定线移动事件的解析方式；该值可能为 `1`、`3` 或其它。
- `offset`：`float`，谱面延迟，单位**秒**；为正数时谱面比音乐快，为负数时谱面比音乐慢。
- `judgeLineList`：`JsonArray`，包含若干 `JsonObject`，每个代表一个判定线。
- `blockAreaList`：`JsonArray`，包含若干 `JsonObject`，每个代表一个噪域；**系 Phigros 4.0.0 新增字段**。

#### 2.3.2 Note 字段

| 字段名 | 类型 | 描述 | 单位 |
| --- | --- | --- | --- |
| `type` | int | note 的类型 | - |
| `time` | int | note 的时间 | `1.875 / bpm` |
| `holdTime` | float | hold 的持续时间（仅 hold，其他为 0.0） | `1.875 / bpm` |
| `positionX` | float | note 的横向坐标 | 宽度单位 |
| `speed` | float | 非 hold：note 的速度倍率；hold：hold 尾的速度，hold 头速度倍率恒为 1 | - |
| `floorPosition` | float | note 判定时距离判定线的高度（仅方便计算） | 高度单位 |

#### 2.3.3 事件

- **speedEvent**：`startTime`（float，`1.875 / bpm`）、`endTime`（float，`1.875 / bpm`）、`value`（float，高度单位）、`floorPosition`（float，速度事件开始时判定线共计流过的速度，仅方便计算，高版本不存在，高度单位）。
- **judgeLineMoveEvent**：
  - `startTime`（float，`1.875 / bpm`）、`endTime`（float，`1.875 / bpm`）。
  - **formatVersion 为 1**：`start`（int，开始坐标）、`end`（int，结束坐标）。坐标计算（Python）：
    ```
    x = (v - v % 1000) // 1000
    y = v % 1000
    ```
    单位：`x` 为 `1 / 880 谱面渲染范围宽度`；`y` 为 `1 / 520 谱面渲染范围高度`。
    转化为 formatVersion 3 的坐标（Python，原事件 `e`、新事件 `ne`）：
    ```
    ne.start = (e.start - e.start % 1000) // 1000
    ne.end = (e.end - e.end % 1000) // 1000
    ne.start2 = e.start % 1000
    ne.end2 = e.end % 1000
    ```
  - **formatVersion 为 3**：`start`（float，开始 x 坐标，谱面渲染范围宽度）、`end`（float，结束 x 坐标，谱面渲染范围宽度）、`start2`（float，开始 y 坐标，谱面渲染范围高度）、`end2`（float，结束 y 坐标，谱面渲染范围高度）。
- **judgeLineRotateEvent**：`startTime`（float，`1.875 / bpm`）、`endTime`（float，`1.875 / bpm`）、`start`（float，角度）、`end`（float，角度）。
- **judgeLineDisappearEvent**：`startTime`（float，`1.875 / bpm`）、`endTime`（float，`1.875 / bpm`）、`start`（float）、`end`（float）。blockArea 下时间格式见 blockArea。

#### 2.3.4 judgeLine 字段

| 字段名 | 类型 | 描述 |
| --- | --- | --- |
| `bpm` | float | 该判定线的 bpm 值 |
| `notesAbove` | JsonArray | 正面下落的音符 |
| `notesBelow` | JsonArray | 反面下落的音符 |
| `speedEvents` | JsonArray | 速度事件 |
| `judgeLineMoveEvents` | JsonArray | 移动事件 |
| `judgeLineRotateEvents` | JsonArray | 旋转事件 |
| `judgeLineDisappearEvents` | JsonArray | 透明度事件 |

坐标单位定义：**宽度单位** = `0.05625 * 谱面渲染范围宽度`；**高度单位** = `0.6 * 谱面渲染范围高度`。所有事件及 Note 的时间项单位均为 `1.875 / bpm` 秒。

### 2.4 blockArea（噪域）

`blockAreaList` 系 **Phigros 4.0.0** 新增字段。

#### 2.4.1 字段

| 字段名 | 类型 | 描述 | 单位 |
| --- | --- | --- | --- |
| `topRightPercentage` | 坐标 | 方块区域右上角坐标 | - |
| `bottomLeftPercentage` | 坐标 | 方块区域左下角坐标 | - |
| `appearTime` | float | 方块出现的时间 | 秒 |
| `enableTime` | float | 方块进入 Active 的时间 | 秒 |
| `disableTime` | float | 方块进入 Disabled 的时间 | 秒 |
| `disappearTime` | float | 方块消失的时间 | 秒 |
| `isSubtract` | bool | 是否为减算方块 | - |
| `rotateEvents` | List\<rotateEvent\> | 旋转事件 | - |
| `moveEvents` | List\<moveEvent\> | 移动事件 | - |
| `scaleEvents` | List\<scaleEvent\> | 缩放事件 | - |

**时间单位**：四个时间点以及下文所有事件的 `time` 都是**音乐时间（秒）**，与判定线事件使用的 `1.875 / bpm` 不同；原版直接拿它们与 `ProgressControl.nowTime`（当前播放时间，秒）比较，不做单位换算。

**坐标系**：`topRightPercentage` 与 `bottomLeftPercentage` 均为含 `x`、`y` 的 `JsonObject`，以谱面渲染范围的**左下角为原点**，`0.0 ~ 1.0` 对应渲染范围边界。取值**不限于** `0.0 ~ 1.0`（官谱存在 `{x: 1.5, y: 1.2}` 与 `{x: 0.5, y: -0.2}`），方块可部分甚至完全落在渲染范围之外。`x`：float，横向坐标，单位**谱面渲染范围宽度**，向右递增；`y`：float，纵向坐标，单位**谱面渲染范围高度**，向上递增。方块区域由这两个对角坐标确定，不要求 `topRightPercentage` 一定在右上。

#### 2.4.2 时序（5 个阶段）

| 区间 | 阶段 | 描述 |
| --- | --- | --- |
| `t < appearTime` 或 `t >= disappearTime` | HiddenBefore / HiddenAfter | 不显示（原版把方块 `transform.position.x` 设为 1000 移出画面） |
| `[appearTime, enableTime - 0.5)` | Disabled | 显示但未激活，**进入时按 0.5 s 渐显** |
| `[enableTime - 0.5, enableTime)` | Ready | 激活前的预备状态 |
| `[enableTime, disableTime)` | Active | 激活（完全显示） |
| `[disableTime, disappearTime)` | Disabled | 退回未激活状态，到 `disappearTime` 不再显示 |

**ready 0.5s 规则**：`0.5` 来自预制件常量 `disabledBlockReadyDuration`（预备时长）与 `disabledBlockShowDuration`（渐显时长），原版固定为 **0.5 秒**，谱面无法修改。`Ready` 的起点 `enableTime - 0.5` 若早于 `appearTime`，方块从 `appearTime` 起才显示。区间长度为 0 时该阶段不存在。

**判定规则**：`appearTime <= t < disappearTime` 时显示；`enableTime <= t < disableTime` 为 Active；其余显示时段为 Disabled。Disabled/Ready/Active 三种状态在原版通过切换到不同层（`disabledLayer` / `readyLayer` / `enabledLayer`，均为层名字符串）区分；**Disabled 到 disappearTime 没有渐隐**，方块直接移出画面。

**appear 渐显规则（原文）**：渐显只在方块由不显示变为显示、**且此时还不是 Active** 时触发一次；若 `appearTime >= enableTime`（一出现就已激活）则没有渐显。

#### 2.4.3 blockArea 下的事件（关键帧形式）

事件只有 `time` 而没有 `endTime`，起始值为上一个事件的对应值，终点值为当前事件的对应值。所有事件的 `time` 单位同样是音乐时间（秒），与四个时间点一致。在第一个事件之前，事件值取默认值（移动为方块中心，缩放为 `(1.0, 1.0)`，旋转为 `0.0`）。

- **rotateEvents**：`anchor`（坐标，旋转中心坐标）、`time`（float，秒）、`easeType`（int，缓动类型）、`rotation`（float，角度）。
- **moveEvents**：`endPosition`（坐标，移动目标坐标（方块中心））、`time`（float，秒）、`easeTypeX`（int，x 方向缓动）、`easeTypeY`（int，y 方向缓动）。
- **scaleEvents**：`anchor`（坐标，缩放中心坐标）、`time`（float，秒）、`easeTypeX`（int）、`easeTypeY`（int）、`scale`（JsonObject，缩放倍率）。
  - `anchor` 为含 `x`、`y` 的 JsonObject，单位与坐标一致（归一化到谱面渲染范围，原点左下，同样可超出 `0.0 ~ 1.0`）；`endPosition` 单位与坐标一致；`scale` 为含 `x`、`y` 的缩放倍率，`(1.0, 1.0)` 表示原始大小。

#### 2.4.4 easeType 取值与曲线（0..14 精确表）

事件值按 `start + (end - start) * f(p)` 计算，`p = (t - 上一个事件的 time) / (当前事件的 time - 上一个事件的 time)`。

| 值 | 名称 | 曲线 f(p) | 描述 |
| --- | --- | --- | --- |
| 0 | Linear | `p` | 线性 |
| 1 | InSine | `p²` | 缓入 |
| 2 | OutSine | `1 - (1 - p)²` | 缓出 |
| 3 | InOutSine | `p < 0.5 ? 0.5 * (2p)² : 1 - 0.5 * (2 - 2p)²` | 缓入缓出 |
| 4 | InQuad | `p³` | 缓入 |
| 5 | OutQuad | `1 - (1 - p)³` | 缓出 |
| 6 | InOutQuad | `p < 0.5 ? 0.5 * (2p)³ : 1 - 0.5 * (2 - 2p)³` | 缓入缓出 |
| 7 | InCubic | `p⁴` | 缓入 |
| 8 | OutCubic | `1 - (1 - p)⁴` | 缓出 |
| 9 | InOutCubic | `p < 0.5 ? 0.5 * (2p)⁴ : 1 - 0.5 * (2 - 2p)⁴` | 缓入缓出 |
| 10 | InQuart | `p⁵` | 缓入 |
| 11 | OutQuart | `1 - (1 - p)⁵` | 缓出 |
| 12 | InOutQuart | `p < 0.5 ? 0.5 * (2p)⁵ : 1 - 0.5 * (2 - 2p)⁵` | 缓入缓出 |
| 13 | Zero | `0` | 恒为 0 |
| 14 | One | `1` | 恒为 1 |

原文注：**枚举名与实际曲线并不一致**。原版用幂函数生成，指数 `n = (type - 1) // 3 + 2`（即按每组的 In 类型算 n）：`InSine / OutSine / InOutSine (n = 2)` 实为二次幂，并未用到正弦；`InQuad (n = 3)` 实为三次幂，`InCubic (n = 4)` 实为四次幂，`InQuart (n = 5)` 实为五次幂。
- `Liner` 为线性（原版枚举名即 `Liner`），等价于不做缓动。
- `Zero` 恒为 0，事件值在整个区间内保持上一个事件的值，到该事件时间点才跳到目标值。
- `One` 恒为 1，事件值在该事件时间点立即跳到目标值。
- `rotateEvents` 只使用单个 `easeType`；`moveEvents` 与 `scaleEvents` 的 x、y 分量分别使用 `easeTypeX` 与 `easeTypeY`。

**实际枚举对应名称表（0..14）：** 0 Linear；1 InQuad；2 OutQuad；3 InOutQuad；4 InCubic；5 OutCubic；6 InOutCubic；7 InQuart；8 OutQuart；9 InOutQuart；10 InQuint；11 OutQuint；12 InOutQuint；13 Zero；14 One。

**实现细节（原文）**：原版 `GetEase.GetEaseWithProgress(progress, type)` 并非直接计算函数，而是「按 1% 采样成 101 项查表 + 线性插值」：`i = (int)(progress * 100)`（向零取整）；`i >= 100` 返回 `table[100]`；`i < 0` 返回 `table[0]`（负进度与超过 1.0 的进度都被夹到端点值）；其余 `(0 <= i < 100)` 返回 `table[i] + (progress * 100 - i) * (table[i + 1] - table[i])`。表中每个 easeType 的 101 项由静态初始化生成：类型 0：`table[i] = i / 100`；类型 1~12：指数 `n = (type - 1) // 3 + 2`（1~3 → 2，4~6 → 3，7~9 → 4，10~12 → 5），缓入为 `(i / 100)ⁿ`，缓出为 `1 - (1 - i / 100)ⁿ`，缓入缓出按上表分段；类型 13（Zero）全为 0；类型 14（One）全为 1。

### 2.5 扩展特性

prpr 在支持 Phigros 官方谱面格式、pec 格式和 rpe 格式之外加入一些谱面特性（特效、视频背景），只在 prpr 及基于其构建的客户端可用。特性配置全部存储在压缩包根目录的 **`extra.json`** 中，需手动编辑 JSON。

#### 2.5.1 extra.json 根字段

- `bpm`：曲目 BPM 预设。格式为数组，元素含 `time`（`[小节数, 分子, 分母]`，如 `[0, 0, 1]`、`[10, 1, 2]`）与 `bpm`。例如 `[{ "time": [0,0,1], "bpm": 200.0 }, { "time": [10,1,2], "bpm": 250.0 }]` 表示最初 BPM 200，在十又二分之一拍转为 250。
- `effects`：`Effect` 数组。
- `videos`：`Video` 数组。

#### 2.5.2 动画变量

动画变量有两种格式：第一种是**单个值**（变量不更改，维持同一值，便于填写）；第二种与 RPE 格式相同，由多个 Event 组成。单个 Event 格式：

```
{
    "startTime": [0, 0, 1],
    "endTime": [0, 0, 1],
    "easingType": 2,
    "easingLeft": 0.0,
    "easingRight": 1.0,
    "start": ...,
    "end": ...
}
```

- `startTime`、`endTime`：事件的开始和结束时间。
- `easingType`：缓动类型。
- `easingLeft`、`easingRight`：可选，代表裁剪缓动的开始与结束位置。
- `start`、`end`：该时间开始/结束处变量的值，类型取决于变量本身，可以是以下任意一种：
  - **`float`**：单个小数；
  - **`vec2`**：两个小数表示的二维向量，用数组表示；
  - **`color`**：四个整数（0-255）表示的颜色，格式为 `[R, G, B, A]`。

#### 2.5.3 Effect

```
{
    "start": [0, 0, 1],
    "end": [0, 0, 1],
    "shader": "着色器名字",
    "global": false,
    "vars": { ... }
}
```

- `start`、`end`：特效开始/结束时间，格式与 RPE 默认时间表示相同（`[小节数, 分子, 分母]`）。
- `shader`：着色器名字，可以是内置着色器或自定义着色器。
- `global`：决定特效是否影响 UI 元素（连击数、暂停按钮等）；可以不填，默认 `false`。
- `vars`：可选项，变量名到动画变量的映射，用于指定着色器参数（uniform 变量）。

#### 2.5.4 内置着色器（10 个）

| 着色器 | 说明 | 参数（名称/类型/默认/范围） |
| --- | --- | --- |
| `chromatic` | 色差效果 | `sampleCount`（整数，默认 3，范围 1-64）：采样次数；`power`（小数，默认 0.01）：强度/偏移距离 |
| `circleBlur` | 圆点模糊，将像素点模糊放大为亮点，建议搭配参数动画 | `size`（小数，默认 10.0）：原点大小，以像素为单位 |
| `fisheye` | 鱼眼效果，power 为负数可做隧洞穿梭效果 | `power`（小数，默认 -0.1）：鱼眼缩放比例 |
| `glitch` | 混乱/错误效果，随时间产生不确定闪烁 | `power`（小数，默认 0.3）：闪烁强度；`rate`（小数，默认 0.6，范围 0-1）：闪烁频率，0 总不闪烁、1 总是闪烁；`speed`（小数，默认 5.0）：闪烁动画速度；`blockCount`（小数，默认 30.5）：错位条带条数（大概）；`colorRate`（小数，默认 0.01，范围 0-1）：色差距离 |
| `grayscale` | 灰度化效果 | `factor`（小数，默认 1.0）：灰度化程度，0 不处理、1 完全处理 |
| `noise` | 噪音效果，附加一层随机模糊 | `seed`（小数，默认 81.0）：随机图案种子；`power`（小数，默认 0.03，范围 0-1）：模糊程度（像素偏移范围） |
| `pixel` | 像素化效果 | `size`（小数，默认 10.0）：像素化后单个像素大小 |
| `radialBlur` | 放射模糊 | `centerX`（小数，默认 0.5，范围 0-1）：放射中心 X 坐标；`centerY`（小数，默认 0.5，范围 0-1）：放射中心 Y 坐标；`power`（小数，默认 0.01，范围 0-1）：放射强度；`sampleCount`（整数，默认 3，范围 1-64）：采样次数 |
| `shockwave` | 冲击波效果，建议配合 `progress` 参数动画 | `progress`（小数，默认 0.2，范围 0-1）：冲击波进度，0 开始到 1 结束；`centerX`（小数，默认 0.5，范围 0-1）：中心 X 坐标；`centerY`（小数，默认 0.5，范围 0-1）：中心 Y 坐标；`width`（小数，默认 0.1）：冲击波宽度；`distortion`（小数，默认 0.8）：扭曲程度；`expand`（小数，默认 10.0）：延伸广度 |
| `vignette` | 虚光照效果，将屏幕边缘调暗或调色 | `color`（颜色，默认黑色 `[r, g, b, a]`）：边缘颜色；`extend`（小数，默认 0.25，范围 0-1）：边缘延伸程度，值越大黑色部分越多；`radius`（小数，默认 15.0）：中央光照大小，值越小受影响范围越大 |

#### 2.5.5 自行编写着色器

用于特效的着色器是**片元着色器**；`shader` 字段填写 `/shader路径`（`/` 必不可少，用于区分内置与自定义）。着色器版本要求为 **GLSL 1.00**。

内置变量：`varying vec2 uv;`（材质 UV）、`uniform vec2 screenSize;`（屏幕大小，是整个屏幕，不只谱面）、`uniform sampler2D screenTexture;`（屏幕材质，也是整个屏幕）、`uniform float time;`（谱面时间，以秒为单位）。另有存在但片元着色器中无意义、应避免重名的变量：`uniform mat4 Model;`、`uniform mat4 Projection;`、`uniform vec2 UVScale;`。

着色器变量声明格式：`uniform type name; // %def%`，其中 `type` 为类型（目前支持 `float`、`vec2`、`vec4`），`name` 为变量名，`def` 为默认值，三者缺一不可。

#### 2.5.6 视频背景（Video）

prpr 可播放视频背景，但**音频不会被播放**；prpr 谱面上传限制为 **10MB**。

```
{
    "path": "bga.mp4",
    "time": [0, 0, 1],
    "scale": "cropCenter",
    "alpha": 1.0,
    "dim": 0.3
}
```

- `path`：**必填**，视频文件路径；其余四项选填。
- `time`：用拍数表示视频开始时间。
- `scale`：缩放方式，三种取值：`cropCenter`（默认，等比例放大直到填满屏幕）、`inside`（等比例缩放保证整个视频显示在屏幕内）、`fit`（强制拉伸到整个屏幕）。
- `alpha`、`dim`：分别为视频不透明度（透明时显示下方曲绘）和昏暗程度，二者都是**动画变量**。

### 2.6 解锁动画

- 与视频背景不同；解锁动画允许在玩家**初次游玩谱面前**播放一段视频。
- 使用方法（原文）：在 Phira 中导入谱面 → 在 `data/charts/custom` 中按谱面 ID 找到文件夹，拷贝 `info.yml` 到谱面文件夹（注意是 pez 解压出来的文件夹，不是导入 Phira 后的文件夹）→ 向谱面文件夹加入解锁动画（假设文件名为 `unlock.mp4`）→ 在 `info.yml` 中找到 `unlockVideo: null` 一行替换为 `unlockVideo: unlock.mp4`（没有则加一行）→ 重新导入谱面。
- `unlockVideo` 字段本身见第 1 节（`info.yml` 中不必需、String、默认空）。

---

## 3. RPE easingType 对照表（29 项）

原文：`easingType` 是 RPE 用于对应缓动的数字标识，对照表如下。

| 值 | 对应缓动 | 注 |
| --- | --- | --- |
| 1 | Linear | - |
| 2 | Out Sine | - |
| 3 | In Sine | - |
| 4 | Out Quad | - |
| 5 | In Quad | - |
| 6 | In Out Sine | - |
| 7 | In Out Quad | - |
| 8 | Out Cubic | - |
| 9 | In Cubic | - |
| 10 | Out Quart | - |
| 11 | In Quart | - |
| 12 | In Out Cubic | - |
| 13 | In Out Quart | - |
| 14 | Out Quint | - |
| 15 | In Quint | - |
| 16 | Out Expo | - |
| 17 | In Expo | - |
| 18 | Out Circ | - |
| 19 | In Circ | - |
| 20 | Out Back | - |
| 21 | In Back | - |
| 22 | In Out Circ | - |
| 23 | In Out Back | - |
| 24 | Out Elastic | - |
| 25 | In Elastic | - |
| 26 | Out Bounce | - |
| 27 | In Bounce | - |
| 28 | In Out Bounce | - |
| 29 | In Out Elastic | **无法在速度事件使用** |

原文补充：**RPE 1.7.0 版本恢复了 29 号缓动的使用。**

**关于 easingType 范围的说明**：文档**没有**用文字明确写出「范围 1~29」这样的表述（`NOT STATED`）。但文档给出的代码示例体现了取值范围被夹取到 `1..len(ease_funcs)`，而 `ease_funcs` 共 29 项（即 1..29）：
```python
if not isinstance(self.easingType, int): self.easingType = 1
self.easingType = 1 if self.easingType < 1 else (len(rpe_easing.ease_funcs) if self.easingType > len(rpe_easing.ease_funcs) else self.easingType)
self.easingFunc = rpe_easing.ease_funcs[self.easingType - 1]
```
文档同时给出完整 29 项 lambda 列表（linear→1、out sine→2 … io elastic→29），与上表一致。

**注意**：文档另一处（`缓动事件`/`Event` 字段）写的是 `easingType` 默认值为 `1`；在 PEC 中「缓动类型编号对照与 RPE 一致，请参考对照表」。

---

## 4. 关于 offset 的明确表述

| 位置 | 类型/单位 | 原文表述 |
| --- | --- | --- |
| Phira `info.yml` → `offset` | f32 浮点数，**秒**，默认 `0.0` | 「谱面相对于音乐之间的时间延迟(秒)，即该值为正时相比于该值为零时：若两种情况中音乐同时开始，则 `offset` 为正时谱面开始更晚；若两种情况中谱面同时开始，则 `offset` 为正时音乐开始更早」 |
| RPE `META.offset` | int，**毫秒**，默认见代码 `meta.get("offset", 0)` | 「`offset` 字段为负数时，音乐应该在谱面开始前 `-offset` 毫秒时播放；为正数时，音乐应该在谱面开始后 `offset` 毫秒时播放」 |
| Phigros Official → `offset` | float，**秒** | 「该项为谱面的延迟, 单位为秒；为正数时, 谱面比音乐快, 为负数时, 谱面比音乐慢」 |
| PEC 第一行 | **毫秒**，整数 | 「PEC第一行为谱面的 `offset`，单位为毫秒，是一个整数。虽然是毫秒，但是实际计算时，请减去 175，为什么？我也不清楚，总之此数值始终偏移 175 毫秒。」 |

**四者如何组合/叠加：NOT STATED**。文档没有明确说明 Phira `info.yml.offset`、RPE `META.offset`、Official `offset`、PEC 第一行之间的换算或叠加关系（例如是否相加、是否相互覆盖）。文档仅分别给出各自定义与正负方向。

**PEC 的 175ms 方向（原文）**：实际计算时「请减去 175」，即实际使用值 = 行内 `offset` − 175；文档未给出为何偏移，且说明「此数值始终偏移 175 毫秒」。

---

## 5. 关于 bpmfactor（乘法 vs 除法）的原文引用

**判定线字段表的说明（`judgeLine` 一节，明确为除法）**：
> 「判定线的当前 BPM 为 `nowBpm / bpmfactor`，**而非** `nowBpm * bpmfactor`。」

**代码示例中出现两种写法（文档内部不一致）**：

（1）`事件插值` / `加载谱面` 一节中的 `Rpe_Chart.sec2beat`、`beat2sec`（**乘法**）：
```python
def sec2beat(self, t: float, bpmfactor: float):
    ...
    for i, e in enumerate(self.BPMList):
        bpmv = e.bpm * bpmfactor
        ...
```

（2）`beat` 一节 `Python 示例` 中的 `sec2beat`、`beat2sec`（**除法**）：
```python
def sec2beat(self, t: float, bpmfactor: float):
    ...
    for i, e in enumerate(self.BPMList):
        bpmv = e.bpm / bpmfactor
        ...
```

**其他相关原文**：
- 字段表：`bpmfactor`：float，BPM因子，此字段无法在 RPE 中编辑，默认 `1.0`。
- 加载代码：`bpmfactor = judgeLine_item.get("bpmfactor", 1.0)`（默认 `1.0`）。

**结论**：文字明确为**除法**（`nowBpm / bpmfactor`）；但文档自带的两段 Python 示例相互矛盾（一段 `*`、一段 `/`）。

---

## 6. 关于 rotateWithFather 的默认值（旧谱面 vs 新谱面）

字段表（`judgeLine`）：
- `rotateWithFather`：`bool`，描述「子线是否继承父线的旋转角度，若为 `true` 则继承，否则不继承」，**默认值 `true`**，加入版本 **163**。

原文补充：
> 「父线允许嵌套，父线是否影响子线的旋转角度取决于 `rotateWithFather` 是否为 `true`，**若不存在此字段应视为 `false`**（兼容163以前的版本）。」

**结论**：
- **新谱面 / 含该字段的谱面**：字段存在时按其值处理，字段表默认值为 `true`（**163** 版本起加入）。
- **旧谱面 / 163 以前版本（字段不存在）**：应视为 `false`（不继承父线旋转）。
- 注意：字段表默认值 `true` 与「字段缺失视为 `false`」表述之间存在口径差异——**存在该字段时默认 true，缺失该字段时按 false 处理（兼容旧版）**。

---

## 7. 审计中发现的冲突 / 疑点

1. **`bpmfactor` 运算方向不一致**：文字明确为除法 `nowBpm / bpmfactor`，但文档附带的 `Rpe_Chart` 代码用 `e.bpm * bpmfactor`，而 `beat` 一节的代码用 `e.bpm / bpmfactor`，两段示例互相矛盾。
2. **`rotateWithFather` 默认口径**：字段表默认值 `true`，但正文要求「字段不存在时视为 `false`（兼容 163 以前）」；即该字段的“默认”在“字段存在”与“字段缺失”两种情形口径不同。
3. **RPE easingType 的“范围”无文字表述**：只通过 29 项对照表和代码夹取逻辑（`1..len(ease_funcs)`）隐含体现，文档未写出显式范围文字。
4. **Official 缓动枚举名与实际曲线不一致**：文档已明确指出 `InSine` 等名称实际是幂函数（二次/三次/四次/五次），并非正弦；并提供了「实际枚举对应名称」表。
5. **RPE `chartTime` 特性已移除**：文档在描述 30 秒无编辑停止计时后标注「（特性被移除）」。
6. **`lineLength` 单位缺失**：文档标注「单位待补充」。
7. **`eventLayers` 空层级行为**：文档称某版本前为 `null`、之后空层级无字段，但未给出确切分界版本（只给出「至少在 143 版本时无字段」）。
8. **PEC 格式已停止更新**：文档声明「此格式已停止更新」，且「不保证行为的准确性」。
