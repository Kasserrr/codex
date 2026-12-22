<!-- zh-mirror source=codex-rs/skills/src/assets/samples/imagegen/references/prompting.md blob=5a826563580bc014897fa61629314ae8a6171513 -->

# 提示词最佳实践

这些提示词原则由该 skill 的两种顶层模式共用：
- 内置 `image_gen` 工具（默认）
- 显式的 `scripts/image_gen.py` CLI 回退

本文件讨论提示词的结构、具体程度和迭代。`quality`、`input_fidelity`、蒙版、输出格式和输出路径等仅供回退使用的执行控制项位于回退文档中。

## 目录
- [结构](#structure)
- [具体程度策略](#specificity-policy)
- [允许和不允许的扩充](#allowed-and-disallowed-augmentation)
- [构图与布局](#composition-and-layout)
- [约束与不变项](#constraints-and-invariants)
- [图像中的文本](#text-in-images)
- [输入图像与参考](#input-images-and-references)
- [有意识地迭代](#iterate-deliberately)
- [透明图像](#transparent-images)
- [仅供回退使用的执行控制项](#fallback-only-execution-controls)
- [用例技巧](#use-case-tips)
- [在哪里找到可复制粘贴的配方](#where-to-find-copypaste-recipes)

## 结构
- 使用一致的顺序：场景/背景 -> 主体 -> 关键细节 -> 约束 -> 输出意图。
- 包含预期用途（广告、UI 样机、信息图），以设定精致程度。
- 对于复杂请求，使用简短的带标签的行，而不是一个长段落。

## 具体程度策略
- 如果用户的提示词已经具体且详细，将其规范化为简洁清晰的规格，不添加创意性要求。
- 如果提示词较为笼统，当有品位的细节能实质性改善输出时，你可以添加。
- 将 `sample-prompts.md` 中的示例视为完整编写好的配方，而不是对每个请求默认添加的扩充量。
- 对于照片级写实，当这就是目标时，直接写入 `photorealistic`，并加上具体的真实世界质感，例如毛孔、皱纹、织物磨损、材质纹理或不完美的日常细节。

## 允许和不允许的扩充

对笼统提示词允许的扩充：
- 构图和取景提示
- 预期用途或精致程度提示
- 实用的布局指引
- 支持该请求的合理场景具体化

不要添加：
- 未暗示的额外人物、道具或物体
- 未暗示的品牌配色、口号或故事情节
- 随意指定左右侧的摆放位置，除非周围布局支持这样做

## 构图与布局
- 只有在有实质性帮助时，才指定取景和视角（特写、广角、俯视）以及摆放位置。
- 如果素材明显需要为 UI 或文案留出空间，要指明留白。
- 避免做出左/右布局决策，除非用户或周围布局支持这样做。
- 对于人物，当身体取景、比例、视线以及与物体的互动很重要时，要加以描述（`full body visible`（全身可见）、`looking down at the book`（低头看着书）、`hands naturally gripping the handlebars`（双手自然握住车把））。

## 约束与不变项
- 说明哪些内容不得改变（`keep background unchanged`（保持背景不变））。
- 对于编辑，写明 `change only X; keep Y unchanged`（只更改 X；保持 Y 不变），并在每次迭代时重复不变项，以减少漂移。

## 图像中的文本
- 将字面文本放在引号中或使用全大写，并指定字体排印（字体样式、大小、颜色、摆放位置）。
- 如果准确性很重要，逐个字母拼出不常见的单词。
- 对于图像内文案，要求逐字呈现且没有多余字符。
- 在 CLI 回退模式下，对小号文本、密集的信息图、数据密集的幻灯片、多字体布局、图例、坐标轴和脚注使用 `medium` 或 `high` 质量。

## 输入图像与参考
- 不要假定提供的每张图像都是编辑目标。
- 按索引和角色标注每张图像（`Image 1: edit target`（Image 1：编辑目标）、`Image 2: style reference`（Image 2：风格参考））。
- 如果用户提供图像是为了给出风格、构图或氛围指引，并未要求修改它们，则将该请求视为带参考的生成。
- 如果用户要求在更改特定部分的同时保留现有图像，则将该请求视为编辑。
- 对于合成，描述各图像如何互动（`place the subject from Image 2 into Image 1`（将 Image 2 中的主体放入 Image 1））。

## 有意识地迭代
- 从简洁的基础提示词开始，然后每次进行一处小的更改。
- 迭代时重新指明关键约束。
- 优先每次只提出一项有针对性的后续请求，而不是重写整个提示词。

## 透明图像
- 要求内置 `image_gen` 生成真正透明的背景，并保留其 alpha。

## 仅供回退使用的执行控制项
- `quality`、`input_fidelity`、显式蒙版、输出格式和输出路径是仅供回退使用的执行控制项。
- 不要假定它们是内置 `image_gen` 工具的参数。
- 如果用户明确选择 CLI 回退，有关这些控制项，参见 `references/cli.md` 和 `references/image-api.md`。
- 在 CLI 回退模式下，`gpt-image-2` 是默认模型。它支持 `quality=low|medium|high|auto`；将 `low` 用于快速草稿和缩略图，对最终素材则改用 `medium`、`high` 或 `auto`。
- `gpt-image-2` 始终对图像输入使用高保真度，因此使用该模型时不要设置 `input_fidelity`。
- CLI `gpt-image-2` 不支持 `background=transparent`；除非用户明确要求使用 `gpt-image-1.5`，否则在使用该模型之前要先询问。
- 如果用户要求用 `gpt-image-2` 生成 4K 风格的输出，横向使用 `3840x2160`，纵向使用 `2160x3840`。

## 用例技巧
生成：
- photorealistic-natural：编写提示词时，就像在当下瞬间拍下一张真实照片；使用摄影语言（镜头、光照、取景）；要求真实质感；除非有要求，否则避免过度风格化的精修感。
- product-mockup：描述产品/包装和材质；确保轮廓干净、标签清晰；如果需要图像内文本，要求逐字呈现并指定字体排印。
- ui-mockup：先描述目标保真度（可交付的样机图或低保真线框图），然后专注于布局、层级和实用的 UI 元素；避免使用概念图语言。
- infographic-diagram：定义受众和布局流向；明确标注各部分；要求文本逐字呈现；在 CLI 模式下，对密集标签优先使用更高质量。
- logo-brand：保持简洁且可缩放；要求鲜明的轮廓和均衡的留白；除非有要求，否则避免装饰性点缀。
- ads-marketing：像撰写创意简报一样编写；包含品牌定位、受众、期望的氛围和场景，如果必须出现文本，还要包含确切的标语。
- productivity-visual：指明确切的产物（幻灯片、图表、工作流图），定义画布和层级，提供真实的标签/数据，并要求字体排印易读、间距精致。
- scientific-educational：定义受众、课程目标、必需的标签、科学约束、箭头以及便于快速浏览的留白。
- illustration-story：定义分格或场景节拍；使每个动作都具体。
- stylized-concept：指定风格线索、材质表面效果和渲染方式（3D、绘画感、黏土），但不要编造新的故事元素。
- historical-scene：说明地点/日期和所需的时代准确性；约束服装、道具和环境，使其与该时代相符。

编辑：
- text-localization：只更改文本；保留布局、字体排印、间距和层级；除非需要，否则不增加多余的词，也不重新排版。
- identity-preserve：锁定身份特征（面部、身体、姿势、头发、表情）；只更改指定的元素；匹配光照和阴影。
- precise-object-edit：明确指定要移除/替换什么；保留周围的纹理和光照；保持其他一切不变。
- lighting-weather：只更改环境条件（光线、阴影、大气氛围、降水）；保持几何结构、取景和主体身份特征。
- background-extraction：要求在真正透明的背景上生成干净的抠图；保留精细边缘和标签文本；无光晕，不改变风格。
- style-transfer：指定要保留的风格线索（配色、纹理、笔触）以及必须更改的内容；加上 `no extra elements`（无多余元素）以防止漂移。
- compositing：按索引引用输入；指定什么移动到哪里；匹配光照、透视和比例；保持基础取景不变。
- sketch-to-render：保留布局、比例和透视；选择能支持所提供草图的材质和光照，不添加新元素。

## 在哪里找到可复制粘贴的配方
有关可复制粘贴的提示词规格（仅为示例），参见 `references/sample-prompts.md`。本文件侧重于原则、具体程度和迭代模式。
