<!-- zh-mirror source=codex-rs/skills/src/assets/samples/imagegen/references/sample-prompts.md blob=3e6b46fd02ed7bc85d771a1c35c1c85e9db16ddd -->

# 示例提示词（可复制粘贴）

这些提示词配方由该 skill 的两种顶层模式共用：
- 内置 `image_gen` 工具（默认）
- `scripts/image_gen.py` CLI 回退，用于明确提出或经用户确认的 CLI/API/模型请求

将这些用作起点。它们是特意写得完整的提示词配方，而不是对每个用户请求默认添加的扩充量。

改编用户的提示词时：
- 保留用户提供的要求
- 只按照 `SKILL.md` 中的具体程度策略添加细节
- 不要将下面的每个示例都视为允许编造额外故事元素

带标签的行是提示词脚手架，而不是封闭的 schema。`Asset type` 和 `Input images` 是仅用于提示词的脚手架；CLI 不会将它们作为专用标志提供。

显式 CLI 标志、`quality`、`input_fidelity`、蒙版、输出格式和本地输出路径等执行细节取决于模式。默认使用内置 `image_gen`，直接请求透明背景，并保留生成的 alpha；只有当用户选择或确认该回退时，才应用 CLI 专用控制项。

CLI 模型说明：
- `gpt-image-2` 是新工作流的回退 CLI 默认模型。
- `gpt-image-2` 支持的 `quality` 值为 `low`、`medium`、`high` 和 `auto`。
- 对于 4K 风格的 `gpt-image-2` 输出，使用 `3840x2160` 或 `2160x3840`。
- CLI `gpt-image-2` 不支持 `background=transparent`；除非用户明确要求使用 `gpt-image-1.5`，否则在使用该模型之前要先询问。
- 使用 `gpt-image-2` 时不要设置 `input_fidelity`；图像输入已经使用高保真度。

有关提示词原则（结构、具体程度、不变项、迭代），参见 `references/prompting.md`。

## 生成

### photorealistic-natural
```
Use case: photorealistic-natural
Primary request: 一位年长水手在小渔船上整理渔网的抓拍照片
Scene/backdrop: 带有柔和薄雾的近岸水面
Subject: 饱经风霜的皮肤，带有皱纹和日晒质感
Style/medium: 照片级写实的抓拍照片
Composition/framing: 中近景，平视
Lighting/mood: 柔和的海岸日光，浅景深，细微的胶片颗粒
Materials/textures: 真实的皮肤质感、磨旧的织物、被海盐侵蚀的木材
Constraints: 自然的色彩平衡；无过度修饰；不美化；无水印
Avoid: 影棚精修感；摆拍感
```

### product-mockup
```
Use case: product-mockup
Primary request: 一张高端产品照片，展示带有极简标签的哑光黑色洗发水瓶
Scene/backdrop: 从浅灰到白色的干净影棚渐变
Subject: 单个瓶子居中，带有细微倒影
Style/medium: 高端产品摄影
Composition/framing: 居中，略带四分之三角度，四周留有充足空间
Lighting/mood: 柔光箱照明，干净的高光，受控的阴影
Materials/textures: 哑光塑料，清晰的标签印刷
Constraints: 无 logo 或商标；无水印
```

### ui-mockup
```
Use case: ui-mockup
Primary request: 本地农贸市场的移动应用主屏幕，展示商贩和每日特惠
Asset type: 移动应用屏幕
Style/medium: 真实的产品 UI，而非概念图
Composition/framing: 干净的竖向移动端布局，层级清晰
Constraints: 实用的布局，清晰的字体排印，无 logo 或商标，无水印
```

### infographic-diagram
```
Use case: infographic-diagram
Primary request: 自动咖啡机工作流程的详细信息图
Scene/backdrop: 干净的浅色中性背景
Subject: 豆仓 -> 磨豆机 -> 冲煮组件 -> 锅炉 -> 水箱 -> 滴水盘
Style/medium: 干净的类矢量信息图，带有清晰的引注和箭头
Composition/framing: 竖向海报布局，自上而下的流向
Text (verbatim): "Bean Hopper", "Grinder", "Brew Group", "Boiler", "Water Tank", "Drip Tray"
Constraints: 清晰的标签，强烈的对比度，无 logo 或商标，无水印
```

### scientific-educational
```
Use case: scientific-educational
Primary request: 面向高中生的生物学图表，标题为 "Cellular Respiration at a Glance"
Scene/backdrop: 干净的白色课堂讲义背景
Subject: 葡萄糖在细胞内转化为能量；包括糖酵解、克雷布斯循环和电子传递链
Style/medium: 扁平的科学图表，具有一致的图标、箭头和易读的标签
Composition/framing: 横向幻灯片式布局，层级清晰，留白充足
Text (verbatim): "Cellular Respiration at a Glance", "Glucose", "Pyruvate", "ATP", "NADH", "FADH2", "CO2", "O2", "H2O"
Constraints: 科学上合理；避免过小的文本；无多余装饰；无水印
```

### logo-brand
```
Use case: logo-brand
Primary request: 为本地面包店 "Field & Flour" 设计的原创 logo
Style/medium: 矢量 logo 标志；纯平色彩；极简
Composition/framing: 单个 logo 居中置于纯色背景上，四周留有充足空间
Constraints: 鲜明的轮廓，均衡的留白；仅限原创设计；除非必不可少，否则无渐变；无商标；无水印
```

### illustration-story
```
Use case: illustration-story
Primary request: 关于宠物被独自留在家中的 4 格漫画
Scene/backdrop: 各分格均为温馨的客厅
Subject: 宠物对主人离开作出反应，随后放松下来，然后恢复端庄的姿态
Style/medium: 分格清晰的漫画插画
Composition/framing: 4 个大小相等的竖向分格，每格的动作清晰易读
Constraints: 无文本；无 logo 或商标；无水印
```

### stylized-concept
```
Use case: stylized-concept
Primary request: 洞穴般空旷的机库内部，带有高大的支撑梁和飘动的雾气
Scene/backdrop: 工业机库内部，纵深宏大，薄雾
Subject: 停放在中心附近的小型航天飞机
Style/medium: 电影感概念图，工业写实风格
Composition/framing: 广角，低角度
Lighting/mood: 穿透雾气的体积光束
Constraints: 无 logo 或商标；无水印
```

### ads-marketing
```
Use case: ads-marketing
Primary request: 为名为 Thread 的街头服饰品牌制作的营销活动图像
Subject: 一群朋友在时尚的都市环境中一起闲聚
Style/medium: 精致的青年街头服饰营销摄影
Composition/framing: 竖向广告布局，姿势自然，并融入标题空间
Lighting/mood: 现代、充满活力、有品位
Text (verbatim): "Yours to Create."
Constraints: 标语恰好呈现一次；干净易读的字体排印；无多余文本；无水印；无无关 logo
```

### productivity-visual
```
Use case: productivity-visual
Primary request: 一张标题为 "Market Opportunity" 的路演演示文稿幻灯片
Asset type: 融资幻灯片图像
Style/medium: 干净现代的演示文稿幻灯片，白色背景，清晰的无衬线字体
Subject: TAM/SAM/SOM 同心圆图，外加一个从 2021 年到 2026 年的小型增长条形图
Composition/framing: 16:9 横向幻灯片，数据层级清晰，间距精致
Text (verbatim): "Market Opportunity", "TAM: $42B", "SAM: $8.7B", "SOM: $340M", "AGI Research, 2024", "Internal analysis"
Constraints: 易读的标签，无剪贴画，无图库照片，无装饰性杂物，无水印
```

### historical-scene
```
Use case: historical-scene
Primary request: 1969 年 8 月 16 日纽约州贝塞尔的户外人群场景
Scene/backdrop: 开阔的田野，带有符合时代的舞台布置
Subject: 身着符合时代特征服装的人群，真实可信的环境
Style/medium: 照片级写实照片
Composition/framing: 全景，平视
Constraints: 符合时代特征的细节；无现代物品；无 logo 或商标；无水印
```

## 素材类型模板（与分类对应）

### 网站素材模板
```
Use case: <photorealistic-natural|stylized-concept|product-mockup|infographic-diagram|ui-mockup>
Asset type: <hero image / section illustration / blog header>（主视觉图 / 版块插画 / 博客头图）
Primary request: <short description>（简短描述）
Scene/backdrop: <environment or abstract backdrop>（环境或抽象背景）
Subject: <main subject>（主要主体）
Style/medium: <photo/illustration/3D>（照片/插画/3D）
Composition/framing: <wide/centered; note usable negative space only if needed>（宽幅/居中；仅在需要时注明可用留白）
Lighting/mood: <soft/bright/neutral>（柔和/明亮/中性）
Color palette: <brand colors or neutral>（品牌色或中性色）
Constraints: <no text; no logos; no watermark; leave room for UI if needed>（无文本；无 logo；无水印；如有需要，为 UI 留出空间）
```

### 网站素材示例：极简主视觉背景
```
Use case: stylized-concept
Asset type: 落地页主视觉背景
Primary request: 带有柔和渐变和细微纹理的极简抽象背景
Style/medium: 哑光插画 / 柔和渲染的抽象背景
Composition/framing: 宽幅构图，带有可用于页面文案的留白
Lighting/mood: 柔和的影棚辉光
Color palette: 克制的中性配色
Constraints: 无文本；无 logo；无水印
```

### 网站素材示例：功能版块插画
```
Use case: stylized-concept
Asset type: 功能版块插画
Primary request: 暗示连接与流动的简单抽象形状
Scene/backdrop: 淡雅的浅灰色背景，带有淡淡的纹理
Style/medium: 扁平插画；柔和阴影；克制的对比度
Composition/framing: 居中的簇状组合；为 UI 留出开阔边距
Color palette: 柔和低饱和的中性配色
Constraints: 无文本；无 logo；无水印
```

### 网站素材示例：博客头图
```
Use case: photorealistic-natural
Asset type: 博客头图
Primary request: 带有笔记本、钢笔和咖啡杯的俯拍桌面场景
Scene/backdrop: 暖色调木质桌面
Style/medium: 照片级写实照片
Composition/framing: 宽幅裁切，留有干净的页面文案空间
Lighting/mood: 柔和的晨光
Constraints: 无文本；无 logo；无水印
```

### 游戏素材模板
```
Use case: stylized-concept
Asset type: <game environment concept art / game character concept / game UI icon / tileable game texture>（游戏环境概念图 / 游戏角色概念图 / 游戏 UI 图标 / 可平铺游戏纹理）
Primary request: <biome/scene/character/icon/material>（生物群系/场景/角色/图标/材质）
Scene/backdrop: <location + set dressing>（地点 + 场景陈设）（如适用）
Subject: <main focal element(s)>（主要焦点元素）
Style/medium: <realistic/stylized>（写实/风格化）；<concept art / character render / UI icon / texture>（概念图 / 角色渲染 / UI 图标 / 纹理）
Composition/framing: <wide/establishing/top-down>（广角/定场/俯视）；<camera angle>（镜头角度）；<focal point placement>（焦点位置）
Lighting/mood: <time of day>（一天中的时段）；<mood>（氛围）；<volumetric/fog/etc>（体积光/雾气/等）
Constraints: 无 logo 或商标；无水印
```

### 游戏素材示例：环境概念图
```
Use case: stylized-concept
Asset type: 游戏环境概念图
Primary request: 洞穴般空旷的机库内部，带有高大的支撑梁和飘动的雾气
Scene/backdrop: 工业机库内部，纵深宏大，薄雾
Subject: 停放在中心附近的小型航天飞机
Style/medium: 电影感概念图，工业写实风格
Composition/framing: 广角，低角度
Lighting/mood: 穿透雾气的体积光束
Constraints: 无 logo 或商标；无水印
```

### 游戏素材示例：角色概念图
```
Use case: stylized-concept
Asset type: 游戏角色概念图
Primary request: 身着多层旅行装备的沙漠斥候角色
Subject: 长外套、挎包、实用的旅行服装
Style/medium: 角色渲染；风格化写实
Composition/framing: 简单背景上的中性英雄姿势
Constraints: 无 logo 或商标；无水印
```

### 游戏素材示例：UI 图标
```
Use case: stylized-concept
Asset type: 游戏 UI 图标
Primary request: 带有细微符文图案的圆形盾牌图标
Style/medium: 手绘风格的游戏 UI 图标
Composition/framing: 图标居中；四周留有充足空间；轮廓清晰
Constraints: 无文本；无背景场景元素；无 logo 或商标；无水印
```

### 游戏素材示例：可平铺纹理
```
Use case: stylized-concept
Asset type: 可平铺游戏纹理
Primary request: 磨损的砂岩块
Style/medium: 无缝可平铺纹理；类 PBR 外观
Scene/backdrop: 仅作中性光照参考
Constraints: 边缘无缝；无明显的焦点元素；无文本；无 logo 或商标；无水印
```

### 线框图模板
```
Use case: ui-mockup
Asset type: 网站线框图
Primary request: <page or flow to sketch>（要绘制草图的页面或流程）
Style/medium: 低保真灰度线框图
Composition/framing: <landscape or portrait to match expected device>（横向或纵向，以匹配预期设备）
Subject: <sections in order; grid/columns; key labels>（按顺序排列的版块；网格/列；关键标签）
Constraints: 无色彩；无 logo；无真实照片；无水印
```

### 线框图示例：首页（桌面端）
```
Use case: ui-mockup
Asset type: 网站线框图
Primary request: 层级清晰的 SaaS 首页布局
Style/medium: 低保真灰度线框图
Subject: 顶部导航；带有标题和 CTA 的主视觉区；三张功能卡片；用户评价条带；定价预览；页脚
Composition/framing: 横向桌面端布局
Constraints: 标注主要区块；无色彩；无 logo；无真实照片；无水印
```

### 线框图示例：定价页
```
Use case: ui-mockup
Asset type: 网站线框图
Primary request: 带有对比表的定价页布局
Style/medium: 低保真灰度线框图
Subject: 页眉；套餐切换开关；3 张定价卡片；对比表；FAQ 折叠面板；页脚
Composition/framing: 桌面端或平板端布局
Constraints: 标注关键区域；无色彩；无 logo；无真实照片；无水印
```

### 线框图示例：移动端新手引导流程
```
Use case: ui-mockup
Asset type: 移动端新手引导线框图
Primary request: 三屏移动端新手引导流程
Style/medium: 低保真灰度线框图
Subject: 第 1 屏为标题和 CTA；第 2 屏为功能要点；第 3 屏为表单字段和 CTA
Composition/framing: 纵向移动端布局
Constraints: 标注各屏幕和区块；无色彩；无 logo；无真实照片；无水印
```

### Logo 模板
```
Use case: logo-brand
Asset type: logo 概念
Primary request: <brand idea or symbol concept>（品牌理念或符号概念）
Style/medium: 矢量 logo 标志；纯平色彩；极简
Composition/framing: 标志居中；轮廓清晰；边距充足
Color palette: <1-2 colors; high contrast>（1-2 种颜色；高对比度）
Text (verbatim): "<exact name>"（确切名称）（仅在需要时）
Constraints: 无渐变；无样机图；无 3D；无水印
```

### Logo 示例：抽象符号标志
```
Use case: logo-brand
Asset type: logo 概念
Primary request: 暗示可持续性与成长的几何叶片符号
Style/medium: 矢量 logo 标志；纯平色彩；极简
Composition/framing: 标志居中；轮廓清晰
Color palette: 深绿色和米白色
Constraints: 除非有要求，否则无文本；无渐变；无样机图；无 3D；无水印
```

### Logo 示例：字母组合标志
```
Use case: logo-brand
Asset type: logo 概念
Primary request: 字母 "AV" 相互交织的字母组合
Style/medium: 矢量 logo 标志；纯平色彩；极简
Composition/framing: 标志居中；间距均衡
Color palette: 白底黑色
Constraints: 无渐变；无样机图；无 3D；无水印
```

### Logo 示例：文字标志
```
Use case: logo-brand
Asset type: logo 概念
Primary request: 为现代工作室设计的干净文字标志
Style/medium: 矢量文字标志；纯平色彩；极简
Text (verbatim): "Studio North"
Composition/framing: 文本居中；字母间距均匀
Constraints: 无渐变；无样机图；无 3D；无水印
```

## 编辑

### text-localization
```
Use case: text-localization
Input images: Image 1: 原始信息图
Primary request: 将 "Bean Hopper"、"Grinder"、"Brew Group"、"Boiler"、"Water Tank" 和 "Drip Tray" 替换为 "Tolva"、"Molino"、"Grupo de infusión"、"Caldera"、"Depósito de agua" 和 "Bandeja de goteo"
Constraints: 只更改文本；保留布局、字体排印、间距和层级；无多余的词；不要改动 logo 或图像内容
```

### identity-preserve
```
Use case: identity-preserve
Input images: Image 1: 人物照片；Image 2..N: 服装参考
Primary request: 仅将服装替换为所提供的衣物
Constraints: 保留面部、体型、姿势、头发、表情和身份特征；匹配光照和阴影；保持背景不变；无配饰或文本
```

### precise-object-edit
```
Use case: precise-object-edit
Input images: Image 1: 房间照片
Primary request: 仅将白色椅子替换为木椅
Constraints: 保留镜头角度、房间光照、地面阴影和周围物体；保持所有其他方面不变
```

### lighting-weather
```
Use case: lighting-weather
Input images: Image 1: 原始照片
Primary request: 使其看起来像飘着小雪的冬日傍晚
Constraints: 保留主体身份特征、几何结构、镜头角度和构图；只更改光照、大气氛围和天气
```

### style-transfer
```
Use case: style-transfer
Input images: Image 1: 风格参考
Primary request: 将 Image 1 的视觉风格应用于纯白背景上一名骑摩托车的男子
Constraints: 保留配色、纹理和笔触；无多余元素
```

### compositing
```
Use case: compositing
Input images: Image 1: 基础场景；Image 2: 要插入的主体
Primary request: 将 Image 2 中的主体放在 Image 1 中的人物旁边
Constraints: 匹配光照、透视和比例；保持基础取景不变；无多余元素
```

### 角色一致性工作流
```
Use case: identity-preserve
Input images: Image 1: 先前的角色锚定插画
Primary request: 用同一角色在新的场景和动作中延续故事
Scene/backdrop: 冬季暴风雪过后的积雪森林
Subject: 同一位年轻的森林主人公，正温柔地帮助一只受惊的松鼠从倒下的树中出来
Style/medium: 与 Image 1 相同的儿童图书水彩插画风格
Constraints: 不要重新设计角色；保留面部特征、比例、服装、配色和个性；无文本；无水印
```

### sketch-to-render
```
Use case: sketch-to-render
Input images: Image 1: 绘图
Primary request: 将该绘图转为照片级写实图像
Constraints: 保留布局、比例和透视；选择逼真的材质和光照；不要添加新元素或文本
```
