<!-- zh-mirror source=codex-rs/skills/src/assets/samples/imagegen/references/image-api.md blob=64eff30ee6ab19671ff31b83c992ac19e9829430 -->

# Image API 速查

本文件仅适用于回退 CLI 模式。当用户明确要求使用 `scripts/image_gen.py` / CLI / API / 模型控制项时，或在用户明确确认某个透明输出请求应使用 `gpt-image-1.5` 真透明回退路径之后，才使用本文件。

这些参数描述的是 Image API 和随附的 CLI 回退接口。不要假定它们是内置 `image_gen` 工具的常规参数。

## 范围
- 此回退 CLI 面向 GPT Image 模型（`gpt-image-2`、`gpt-image-1.5`、`gpt-image-1` 和 `gpt-image-1-mini`）。
- 内置 `image_gen` 工具与回退 CLI 提供的控制项并不相同。

## 模型概要

| 模型 | 质量 | 输入保真度 | 分辨率 | 推荐用途 |
| --- | --- | --- | --- | --- |
| `gpt-image-2` | `low`、`medium`、`high`、`auto` | 始终对图像输入使用高保真度；不要设置 `input_fidelity` | `auto` 或满足下述约束的灵活尺寸 | 新的 CLI/API 工作流的默认选择：高质量生成与编辑、文本密集的图像、照片级写实、合成、对身份特征敏感的编辑，以及看重减少重试次数的工作流 |
| `gpt-image-1.5` | `low`、`medium`、`high`、`auto` | `low`、`high` | `1024x1024`、`1024x1536`、`1536x1024`、`auto` | 真透明背景回退和向后兼容的工作流 |
| `gpt-image-1` | `low`、`medium`、`high`、`auto` | `low`、`high` | `1024x1024`、`1024x1536`、`1536x1024`、`auto` | 旧版兼容 |
| `gpt-image-1-mini` | `low`、`medium`、`high`、`auto` | `low`、`high` | `1024x1024`、`1024x1536`、`1536x1024`、`auto` | 对成本敏感的草稿批次和重要性较低的预览 |

## gpt-image-2 尺寸

`gpt-image-2` 接受 `auto` 或满足所有约束的任意 `WIDTHxHEIGHT` 尺寸：

- 最大边长必须小于或等于 `3840px`。
- 两边都必须是 `16px` 的倍数。
- 长边与短边之比不得超过 `3:1`。
- 总像素数必须不少于 `655,360` 且不多于 `8,294,400`。

常用尺寸：

| 标签 | 尺寸 | 说明 |
| --- | --- | --- |
| 方形 | `1024x1024` | 典型的快速默认值 |
| 横向 | `1536x1024` | 标准横向 |
| 纵向 | `1024x1536` | 标准纵向 |
| 2K 方形 | `2048x2048` | 较大的方形输出 |
| 2K 横向 | `2048x1152` | 宽屏输出 |
| 4K 横向 | `3840x2160` | 宽屏 4K 输出 |
| 4K 纵向 | `2160x3840` | 竖版 4K 输出 |
| 自动 | `auto` | 默认尺寸 |

方形图像通常生成最快。对于 4K 风格的输出，使用 `3840x2160` 或 `2160x3840`。

## 端点
- 生成：`POST /v1/images/generations`（`client.images.generate(...)`）
- 编辑：`POST /v1/images/edits`（`client.images.edit(...)`）

## GPT Image 模型的核心参数
- `prompt`：文本提示词
- `model`：图像模型
- `n`：图像数量（1-10）
- `size`：`gpt-image-2` 默认为 `auto`；只有 `gpt-image-2` 允许使用灵活的 `WIDTHxHEIGHT` 尺寸；较早的 GPT Image 模型使用 `1024x1024`、`1536x1024`、`1024x1536` 或 `auto`
- `quality`：`low`、`medium`、`high` 或 `auto`
- `background`：所生成输出的透明行为（`transparent`、`opaque` 或 `auto`）；这与提示词中的视觉场景/背景不是一回事
- `output_format`：`png`（默认）、`jpeg`、`webp`
- `output_compression`：0-100（仅限 jpeg/webp）
- `moderation`：`auto`（默认）或 `low`

## 编辑专用参数
- `image`：一张或多张输入图像。对于 GPT Image 模型，你最多可以提供 16 张图像。
- `mask`：可选的蒙版图像
- `input_fidelity`：`low` 或 `high`，仅限支持它的模型；不要为 `gpt-image-2` 设置此参数

`input_fidelity` 的模型特定说明：
- `gpt-image-2` 始终对图像输入使用高保真度，不支持设置 `input_fidelity`。
- `gpt-image-1` 和 `gpt-image-1-mini` 会保留所有输入图像，但第一张图像会获得更丰富的纹理和更精细的细节。
- `gpt-image-1.5` 以更高的保真度保留前 5 张输入图像。

## 透明背景

`gpt-image-2` 目前不支持 Image API 的 `background=transparent` 参数。在显式 CLI/API 回退模式下，如果可以接受“纯色色键背景 + 用 `python "${CODEX_HOME:-$HOME/.codex}/skills/.system/imagegen/scripts/remove_chroma_key.py"` 在本地提取 alpha”的方式，则继续使用 `gpt-image-2`。

只有在用户明确确认该回退之后，才使用 CLI `gpt-image-1.5`，并搭配 `background=transparent` 以及 `png` 或 `webp` 等支持透明的输出格式，除非用户已经要求使用 `gpt-image-1.5`、`scripts/image_gen.py` 或 CLI 回退。如果用户要求真正的/原生透明效果、主体过于复杂而无法干净地移除色键，或本地背景移除未通过验证，则说明其中的取舍，并在切换之前询问。

## 输出
- `data[]` 列表，每张图像带有 `b64_json`
- 随附的 `scripts/image_gen.py` CLI 会为你解码 `b64_json` 并写入输出文件。

## 限制与说明
- 输入图像和蒙版必须小于 50MB。
- 当用户请求更改现有图像时，使用编辑端点。
- 蒙版处理由提示词引导；不保证形状精确。
- 大尺寸和高质量会增加延迟和成本。
- 将 `quality=low` 用于快速草稿、缩略图和快速迭代。将 `medium` 或 `high` 用于最终素材、密集文本、图表、对身份特征敏感的编辑或高分辨率输出。
- 在支持 `input_fidelity` 的模型上，将其设为 high 可能会显著增加输入 token 用量。
- 如果请求因所选 GPT Image 模型不支持某个特定选项而失败，只有当该选项并非用户所要求时，才手动去掉该选项重试。如果需要真透明 CLI 输出，应在切换到 `gpt-image-1.5` 之前先询问，而不是去掉 `background=transparent`，除非用户已经明确选择了该回退。

## 重要边界
- `quality`、`input_fidelity`、显式蒙版、`background`、`output_format` 及相关参数是仅供回退使用的执行控制项。
- 不要假定它们是内置 `image_gen` 工具的参数。
