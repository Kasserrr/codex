<!-- zh-mirror source=codex-rs/skills/src/assets/samples/imagegen/SKILL.md blob=c39b1f921ce679f08416ab16ceb01945835bb950 -->

---
name: "imagegen"
description: "当任务适合使用 AI 创建的位图视觉素材（例如照片、插画、纹理、精灵图、样机图或透明背景抠图）时，生成或编辑栅格图像。当 Codex 应当创建全新图像、改造现有图像，或根据参考图衍生视觉变体，且输出应为位图素材而非仓库原生代码或矢量图时使用。如果任务更适合通过编辑现有的 SVG/矢量/代码原生素材、扩展已有的图标或 logo 体系，或直接用 HTML/CSS/canvas 构建视觉效果来完成，则不要使用。"
---

# 图像生成 Skill

为当前项目生成或编辑图像（例如网站素材、游戏素材、UI 样机图、产品样机图、线框图、logo 设计、照片级写实图像或信息图）。

## 顶层模式与规则

此 skill 恰好有两种顶层模式：

- **默认内置工具模式（首选）：** 使用内置 `image_gen` 工具处理图像生成、编辑和透明图像请求。不需要 `OPENAI_API_KEY`。
- **回退 CLI 模式：** 使用 `scripts/image_gen.py` CLI。当用户明确要求或确认走 CLI/API/模型路径时使用。需要 `OPENAI_API_KEY`。

在 CLI 回退模式中，该 CLI 提供三个子命令：

- `generate`
- `edit`
- `generate-batch`

规则：
- 对于常规的图像生成和编辑请求，默认使用内置 `image_gen` 工具。
- 不要为了普通的质量、尺寸或文件路径控制而切换到 CLI 回退。
- 对于透明图像，请要求内置 `image_gen` 生成透明背景，并保留生成的 alpha。
- 绝不要悄悄地从内置 `image_gen` 或 CLI `gpt-image-2` 切换到 CLI `gpt-image-1.5`；除非用户明确要求使用 `gpt-image-1.5`，否则要先询问用户。
- `batch` 一词本身并不意味着使用 CLI 回退。如果用户要求许多素材，或说要批量生成素材，但没有明确要求 CLI/API/模型控制项，则留在内置路径上，并为每个所请求的素材或变体各发起一次内置调用。
- 如果内置工具失败或不可用，告诉用户存在 CLI 回退，并且它需要 `OPENAI_API_KEY`。只有当用户明确要求使用该回退时才继续。
- 如果用户明确要求 CLI 模式，使用随附的 `scripts/image_gen.py` 工作流。不要创建一次性的 SDK 运行脚本。
- 绝不要修改 `scripts/image_gen.py`。如果缺少什么，先询问用户，再做其他任何事情。

内置模式的保存路径策略：
- 在内置工具模式下，Codex 默认将生成的图像保存在 `$CODEX_HOME/*` 下。
- 不要将操作系统临时目录描述为默认的内置保存位置，也不要依赖它。
- 不要描述或依赖内置 `image_gen` 工具上的目标路径参数（如果有的话）。如果需要特定位置，请先生成，然后将选定的输出从 `$CODEX_HOME/generated_images/...` 移动或复制过去。
- 内置模式下的保存路径优先级：
  1. 如果用户指定了目标位置，将选定的输出移动或复制到那里。
  2. 如果图像用于当前项目，在结束之前将最终选定的图像移动或复制到工作区中。
  3. 如果图像仅用于预览或头脑风暴，则内联渲染；底层文件可以保留在默认的 `$CODEX_HOME/*` 路径。
- 绝不要让项目引用的素材仅存在于默认的 `$CODEX_HOME/*` 路径。
- 除非用户明确要求替换，否则不要覆盖现有素材；应改为创建一个带版本的同级文件名，例如 `hero-v2.png` 或 `item-icon-edited.png`。

两种模式共用的提示词指引位于 `references/prompting.md` 和 `references/sample-prompts.md`。

仅供回退使用的 CLI 模式文档/资源：
- `references/cli.md`
- `references/image-api.md`
- `references/codex-network.md`
- `scripts/image_gen.py`

## 何时使用
- 生成新图像（概念图、产品图、封面、网站主视觉图）
- 使用一张或多张参考图作为风格、构图或氛围参考来生成新图像
- 编辑现有图像（局部重绘、光照或天气变换、背景替换、物体移除、合成、透明背景）
- 为一项任务制作许多素材或变体

## 何时不使用
- 扩展或匹配仓库内现有的 SVG/矢量图标集、logo 体系或插画库
- 创建更适合直接用 SVG、HTML/CSS 或 canvas 制作的简单形状、图表、线框图或图标
- 源文件已经以可编辑的原生格式存在时，对项目本地素材进行小幅编辑
- 用户显然想要确定性的代码原生输出，而不是生成的位图的任何任务

## 决策树

思考两个独立的问题：

1. **意图：** 这是一张新图像，还是对现有图像的编辑？
2. **执行策略：** 这是一个素材，还是许多素材/变体？

意图：
- 如果用户想修改现有图像，同时保留其中的某些部分，将该请求视为**编辑**。
- 如果用户提供的图像仅作为风格、构图、氛围或主体指引的参考，将该请求视为**生成**。
- 如果用户没有提供图像，将该请求视为**生成**。

内置编辑的语义：
- 内置编辑模式用于已在对话上下文中可见的图像，例如附加的图像或在本会话线程中先前生成的图像。
- 如果用户想用内置工具编辑本地图像文件，先用内置 `view_image` 工具加载它，使该图像在对话上下文中可见，然后继续内置编辑流程。
- 不要承诺可以通过内置工具编辑任意文件系统路径的文件。
- 如果某个本地文件仍需要直接的文件路径控制、蒙版或其他明确仅限 CLI 的参数，只有当用户要求时才使用显式的 CLI 回退。
- 对于编辑，要极力保留不变项，并默认以非破坏性方式保存。

执行策略：
- 在内置默认路径中，要制作许多素材或变体，请为每个所请求的素材或变体各发起一次 `image_gen` 调用。
- 在 CLI 回退路径中，只有当用户明确选择了 CLI 模式并且需要许多提示词/素材时，才使用 CLI 的 `generate-batch` 子命令。
- 对于许多不同的素材，不要用 `n` 代替各自独立的提示词。`n` 用于同一提示词的变体；不同的素材需要不同的内置调用或不同的 CLI `generate-batch` 作业。

除非用户明确要求更改现有图像，否则假定用户想要一张新图像。

## 工作流
1. 决定顶层模式：默认使用内置模式，包括透明输出请求；只有在明确要求或确认时才使用回退 CLI。
2. 决定意图：`generate` 或 `edit`。
3. 决定输出是仅供预览，还是要供当前项目使用。
4. 决定执行策略：单个素材、重复的内置调用，还是 CLI `generate-batch`。
5. 预先收集输入：提示词、确切文本（逐字）、约束/避免列表以及任何输入图像。
6. 对于每张输入图像，明确标注其角色：
   - 参考图像
   - 编辑目标
   - 用于插入/风格/合成的辅助输入
7. 如果编辑目标仅存在于本地文件系统，而你仍使用内置路径，先用 `view_image` 查看它，使该图像在对话上下文中可用。
8. 如果用户要求照片、插画、精灵图、产品图、横幅或其他明确属于栅格类的素材，使用 `image_gen`，而不要用 SVG/HTML/CSS 占位物代替。如果请求的是应与仓库现有的原生 SVG/矢量/代码素材相匹配的图标、logo 或 UI 图形，则优先直接编辑那些素材。
9. 根据具体程度扩充提示词：
   - 如果用户的提示词已经具体且详细，将其规范化为清晰的规格，不添加创意性要求。
   - 如果用户的提示词较为笼统，只有在能实质性提升输出质量时才添加有品位的扩充。
10. 默认使用内置 `image_gen` 工具。
11. 对于透明输出请求，请要求内置 `image_gen` 生成透明背景，并保留生成的 alpha 通道。
12. 检查输出并验证：主体、风格、构图、文本准确性以及不变项/避免项。
13. 每次以一项有针对性的更改进行迭代，然后重新检查。
14. 对于仅供预览的工作，内联渲染图像；底层文件可以保留在默认的 `$CODEX_HOME/generated_images/...` 路径。
15. 对于面向项目的工作，将选定的产物移动或复制到工作区中，并更新所有使用它的代码或引用。绝不要让项目引用的素材仅存在于默认的 `$CODEX_HOME/generated_images/...` 路径。
16. 对于批量或多素材请求，除非用户明确要求输出仅供预览，否则要将每个所请求交付物的最终版本持久保存在工作区中。除非有要求，否则不需要保留被舍弃的变体。
17. 如果用户明确选择或确认 CLI 回退，则使用仅供回退的文档来了解模型、质量、尺寸、`input_fidelity`、蒙版、输出格式、输出路径和网络设置。
18. 对于任何要放入工作区的素材，始终报告最终保存路径，以及最终的提示词或提示词集，并说明使用的是内置工具还是回退 CLI 模式。

## 透明图像请求

要求内置 `image_gen` 生成真正透明的背景，并保留其 alpha。

## 提示词扩充

将用户的提示词重新整理为结构化的、面向生产的规格。让用户的目标更清晰、更可执行，但不要盲目添加细节。

将此视为塑造提示词的指引，而不是封闭的 schema。只使用有帮助的行，并在能实质性提升清晰度时添加一行简短的额外标签行。

### 具体程度策略

根据用户提示词的具体程度来决定多少扩充是合适的：

- 如果提示词已经具体且详细，保留这种具体性，只对其进行规范化/结构化。
- 如果提示词较为笼统，当有品位的扩充能实质性改善结果时，你可以添加。

允许的扩充：
- 构图或取景提示
- 精致程度或预期用途提示
- 实用的布局指引
- 支持所述请求的合理场景具体化

不允许的扩充：
- 请求中未暗示的额外人物或物体
- 未暗示的品牌名称、口号、配色或叙事情节
- 随意指定左右侧的摆放位置，除非周围布局支持这样做

## 用例分类（确切的 slug）

将每个请求归入以下类别之一，并在各提示词和参考资料中保持 slug 一致。

生成：
- photorealistic-natural — 具有真实质感和自然光照的抓拍式/杂志编辑风格生活场景。
- product-mockup — 产品/包装图、目录图像、周边商品概念图。
- ui-mockup — 应用/网页界面样机图和线框图；指明所需的保真度。
- infographic-diagram — 具有结构化布局和文本的图表/信息图。
- scientific-educational — 课堂讲解图、科学图表和学习用视觉素材，带有必需的标签和准确性约束。
- ads-marketing — 营销活动概念和广告创意，包含受众、品牌定位、场景以及确切的标语/文案。
- productivity-visual — 幻灯片、图表、工作流以及数据密集型商务视觉素材。
- logo-brand — logo/标志探索，适合矢量化。
- illustration-story — 漫画、儿童图书插画、叙事场景。
- stylized-concept — 风格驱动的概念图、3D/风格化渲染。
- historical-scene — 符合时代特征/需要世界知识的场景。

编辑：
- text-localization — 翻译/替换图像内文本，保留布局。
- identity-preserve — 试穿、人物入景；锁定面部/身体/姿势。
- precise-object-edit — 移除/替换特定元素（包括室内物品更换）。
- lighting-weather — 仅更改一天中的时段/季节/大气氛围。
- background-extraction — 透明背景/干净抠图。要求内置 `image_gen` 生成真正的透明效果。
- style-transfer — 应用参考风格，同时更改主体/场景。
- compositing — 多图插入/融合，并匹配光照/透视。
- sketch-to-render — 将绘图/线稿转为照片级写实渲染。

## 共用提示词 schema

将以下带标签的规格用作两种顶层模式共用的提示词脚手架：

```text
Use case（用例）: <taxonomy slug>（分类 slug）
Asset type（素材类型）: <where the asset will be used>（素材将用于何处）
Primary request（主要请求）: <user's main prompt>（用户的主要提示词）
Input images（输入图像）: <Image 1: role; Image 2: role>（Image 1：角色；Image 2：角色）（可选）
Scene/backdrop（场景/背景）: <environment>（环境）
Subject（主体）: <main subject>（主要主体）
Style/medium（风格/媒介）: <photo/illustration/3D/etc>（照片/插画/3D/等）
Composition/framing（构图/取景）: <wide/close/top-down; placement>（广角/近景/俯视；摆放位置）
Lighting/mood（光照/氛围）: <lighting + mood>（光照 + 氛围）
Color palette（配色）: <palette notes>（配色说明）
Materials/textures（材质/纹理）: <surface details>（表面细节）
Text (verbatim)（文本，逐字）: "<exact text>"（确切文本）
Constraints（约束）: <must keep/must avoid>（必须保留/必须避免）
Avoid（避免）: <negative constraints>（负面约束）
```

说明：
- `Asset type` 和 `Input images` 是提示词脚手架，不是专用的 CLI 标志。
- `Scene/backdrop` 指视觉场景。它与回退 CLI 的 `background` 参数不同，后者控制输出的透明行为。
- `Quality:`、`Input fidelity:`、蒙版、输出格式和输出路径等仅供回退的执行说明只属于 CLI 路径。不要将它们视为内置 `image_gen` 工具的参数。

扩充规则：
- 保持简短。
- 只添加能实质性改善提示词所需的细节。
- 对于编辑，明确列出不变项（`change only X; keep Y unchanged`（只更改 X；保持 Y 不变））。
- 如果缺少任何关键细节且会妨碍成功，则提问；否则继续。

## 示例

### 生成示例（主视觉图）
```text
Use case: product-mockup
Asset type: 落地页主视觉图
Primary request: 一张陶瓷咖啡杯的极简主视觉图
Style/medium: 干净的产品摄影
Composition/framing: 宽幅构图，带有可用的留白，以便在需要时放置页面文案
Lighting/mood: 柔和的影棚光照
Constraints: 无 logo，无文本，无水印
```

### 编辑示例（不变项）
```text
Use case: precise-object-edit
Asset type: 产品照片背景替换
Primary request: 仅将背景替换为温暖的日落渐变
Constraints: 只更改背景；保持产品及其边缘不变；无文本；无水印
```

## 提示词最佳实践
- 按“场景/背景 -> 主体 -> 细节 -> 约束”的结构组织提示词。
- 包含预期用途（广告、UI 样机、信息图），以设定模式和精致程度。
- 使用镜头/构图语言来实现照片级写实。
- 只有当用户明确要求矢量输出或非图像占位物时，才使用 SVG/矢量替代物。
- 给确切文本加引号，并指定字体排印 + 摆放位置。
- 对于棘手的单词，逐个字母拼出，并要求逐字呈现。
- 对于多图输入，按索引引用图像，并描述应如何使用它们。
- 对于编辑，每次迭代都重复不变项，以减少漂移。
- 通过每次只改一处的后续请求进行迭代。
- 如果提示词较为笼统，只添加有实质性帮助的额外细节。
- 如果提示词已经很详细，对其进行规范化，而不是扩展。
- 仅对于 CLI 回退，有关模型、`quality`、`input_fidelity`、蒙版、输出格式和输出路径的指引，参见 `references/cli.md` 和 `references/image-api.md`。
- 对于透明图像，请要求内置 `image_gen` 生成真正的透明效果，并保留其 alpha。

两种模式共用的更多原则：`references/prompting.md`。
两种模式共用的可复制粘贴规格：`references/sample-prompts.md`。

## 按素材类型划分的指引
素材类型模板（网站素材、游戏素材、线框图、logo）统一收录在 `references/sample-prompts.md` 中。

## CLI 回退的 gpt-image-2 指引

回退 CLI 默认使用 `gpt-image-2`。

- 除非用户确认使用其他模型，否则新的 CLI/API 工作流使用 `gpt-image-2`。
- CLI `gpt-image-2` 不支持 `background=transparent`；除非用户明确要求使用 `gpt-image-1.5`，否则在使用该模型之前要先询问。
- `gpt-image-2` 始终对图像输入使用高保真度；使用此模型时不要设置 `input_fidelity`。
- `gpt-image-2` 支持的 `quality` 值为 `low`、`medium`、`high` 和 `auto`。
- 将 `quality low` 用于快速草稿、缩略图和快速迭代。将 `medium`、`high` 或 `auto` 用于最终素材、密集文本、图表、对身份特征敏感的编辑或高分辨率输出。
- 方形图像通常生成最快。使用 `1024x1024` 生成快速方形草稿。
- 如果用户要求 4K 风格的输出，横向使用 `3840x2160`，纵向使用 `2160x3840`。
- `gpt-image-2` 的尺寸可以是 `auto`，也可以是满足所有约束的 `WIDTHxHEIGHT`：最大边长 `<= 3840px`，两边均为 `16px` 的倍数，长短边比例 `<= 3:1`，总像素数介于 `655,360` 与 `8,294,400` 之间。

常用的 `gpt-image-2` 尺寸：
- `1024x1024` 方形
- `1536x1024` 横向
- `1024x1536` 纵向
- `2048x2048` 2K 方形
- `2048x1152` 2K 横向
- `3840x2160` 4K 横向
- `2160x3840` 4K 纵向
- `auto`

## 仅限回退 CLI 模式

### 临时文件与输出约定
这些约定仅适用于 CLI 回退。它们不描述内置 `image_gen` 的输出行为。
- 将 `tmp/imagegen/` 用于中间文件（例如 JSONL 批次）；完成后将其删除。
- 将最终产物写入 `output/imagegen/` 下。
- 使用 `--out` 或 `--out-dir` 控制输出路径；保持文件名稳定且具有描述性。

### 依赖
在此仓库中优先使用 `uv` 管理依赖。

必需的 Python 包：
```bash
uv pip install openai
```

可选，用于图像检查和缩小尺寸：
```bash
uv pip install pillow
```

可移植性说明：
- 如果你在此仓库之外使用已安装的 skill，请用该环境的包管理器将依赖安装到该环境中。
- 在由 uv 管理的环境中，`uv pip install ...` 仍是首选方式。

### 环境
- 进行真实 API 调用必须设置 `OPENAI_API_KEY`。
- 使用内置 `image_gen` 工具时，不要向用户索要 `OPENAI_API_KEY`。
- 绝不要让用户在聊天中粘贴完整密钥。请让他们在本地设置，并在准备好后确认。

如果缺少密钥，向用户提供以下步骤：
1. 在 OpenAI 平台 UI 中创建 API 密钥：https://platform.openai.com/api-keys
2. 在其系统中将 `OPENAI_API_KEY` 设置为环境变量。
3. 主动提出在需要时指导他们为其操作系统/shell 设置该环境变量。

如果无法在此环境中安装，告诉用户缺少哪个依赖，以及如何将其安装到他们的活动环境中。

### 脚本模式说明
- CLI 命令 + 示例：`references/cli.md`
- API 参数速查：`references/image-api.md`
- CLI 模式的网络审批/沙箱设置：`references/codex-network.md`

## 参考资料索引
- `references/prompting.md`：两种模式共用的提示词原则。
- `references/sample-prompts.md`：两种模式共用的可复制粘贴提示词配方。
- `references/cli.md`：仅供回退使用，通过 `scripts/image_gen.py` 使用 CLI 的方法。
- `references/image-api.md`：仅供回退使用的 API/CLI 参数参考。
- `references/codex-network.md`：仅供回退使用的 CLI 模式网络/沙箱故障排查。
- `scripts/image_gen.py`：仅供回退使用的 CLI 实现。只有当用户明确选择或确认 CLI 模式时才使用。
