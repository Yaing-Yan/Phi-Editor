# 运行时行为

## 求值顺序（RPE）

1. 计算每条判定线的世界矩阵：`parentWorld * T(moveX*2/1350, moveY*2/900) * R(-rotate) * S(scaleX, scaleY)`；父线循环时停止。
2. 判定线透明度 = 各层 `alphaEvents` 相加 / 255。
3. 音符可见性：`visibleTime` 是「提前多少秒可见」，`chartTime >= noteTime - visibleTime` 时可见（默认 999999 表示始终可见，依据 ReChigros `NoteBatch` 的剔除条件）。
4. 音符：`x = positionX/675`；`y = (floor(t_note) - floor(t)) * speed + yOffset*2/900*speed`；`floor = ∫speed dt * 10/45/0.83175`（各层相加）。
4. Controls 以距离 `(floor_diff + yOffset) * 450` 为自变量：`alpha` 乘透明度、`size` 乘宽度（非 Hold）、`pos` 乘 X（非 Hold）、`y` 缩放位移（非 Hold）、`skew` 未在快照中应用。
5. 背面音符绕原点旋转 180°。
6. 世界矩阵作用于音符局部矩阵，得到位置/旋转/缩放。

## 求值顺序（Official）

1. `r = 60/32/bpm`。
2. 位置：`x = -1 + 2*start`，`y = (-1 + 2*start2)/aspect`；旋转直接使用事件值。
3. 音符：`x = positionX * 2*9/160`；`y = (floor_note - floor_line) * speed`；Hold 头部 `speed = 1`，尾部 `speed = note.speed`，`end_height = start_height + holdTime*speed*r/0.83175`。
4. 背面音符旋转 180°。

## 噪域

- 阶段：`Hidden (t < appear || t >= disappear)`、`Disabled`、`Active (enable <= t < disable)`。
- 可见非激活且 `t < appear + 0.5` 时透明度 = `(t-appear)/0.5`；否则 1；隐藏为 0。
- 变换：缩放先于旋转，均绕各自 anchor；移动作用于中心。
- 缓动：0–14 的 101 项查表；13 = 0，14 = 1。

## 判定（应用层）

- Perfect ≤ 0.08 s，Good ≤ 0.16 s，Bad ≤ 0.22 s（提前 0.05 s 也计入 Bad）。
- 横向容差：`0.21/(16/9)*2 * max(0.2, width)`。
- 超过窗口未命中 = Miss。

## 沉浸录入

- 直接模式：所有输入都创建；智能模式：仅当探测到已有音符 Perfect 命中时忽略创建。
- BPM 约束：按下时创建首个候选，随后每 `intervalBeats` 在候选时刻插值手指 X、探测、必要时创建，并始终推进。
- 同批冻结已有音符集合，避免新音符吞掉多指输入。
- 暂停/恢复不补填暂停区间。
