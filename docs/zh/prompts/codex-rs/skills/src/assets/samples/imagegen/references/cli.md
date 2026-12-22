<!-- zh-mirror source=codex-rs/skills/src/assets/samples/imagegen/references/cli.md blob=748c83c745b6f010d4afba27224cb947c02e9485 -->

# CLI 参考（`scripts/image_gen.py`）

本文件仅适用于回退 CLI 模式。当用户明确要求使用 `scripts/image_gen.py` / CLI / API / 模型控制项时，或在用户明确确认某个透明输出请求应使用 `gpt-image-1.5` 真透明回退路径之后，才阅读本文件。

`generate-batch` 是此回退路径中的一个 CLI 子命令。它不是该 skill 的顶层模式。
用户请求中的 `batch` 一词本身并不表示选择使用 CLI。

## 此 CLI 的功能
- `generate`：根据提示词生成新图像
- `edit`：编辑一张或多张现有图像
- `generate-batch`：在用户明确选择 CLI/API/模型控制项之后，根据 JSONL 文件运行许多生成作业

真实 API 调用需要**网络访问** + `OPENAI_API_KEY`。`--dry-run` 则不需要。

## 快速开始（适用于任何仓库）
为该 skill 的 CLI 设置一个稳定路径（默认 `CODEX_HOME` 为 `~/.codex`）：

```
export CODEX_HOME="${CODEX_HOME:-$HOME/.codex}"
export IMAGE_GEN="$CODEX_HOME/skills/.system/imagegen/scripts/image_gen.py"
```

用该环境的包管理器将依赖安装到该环境中。在由 uv 管理的环境中，`uv pip install ...` 仍是首选方式。

## 快速开始

试运行（不调用 API；不需要网络；不需要 `openai` 包）：

```bash
python "$IMAGE_GEN" generate \
  --prompt "Test" \
  --out output/imagegen/test.png \
  --dry-run
```

说明：
- 单次试运行会打印 API 载荷和计算得出的输出路径。
- 仓库本地的最终文件应当放在 `output/imagegen/` 下。

生成（需要 `OPENAI_API_KEY` + 网络）：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A cozy alpine cabin at dawn" \
  --size 1024x1024 \
  --out output/imagegen/alpine-cabin.png
```

编辑：

```bash
python "$IMAGE_GEN" edit \
  --image input.png \
  --prompt "Replace only the background with a warm sunset" \
  --out output/imagegen/sunset-edit.png
```

## 防护规则
- 激活正确的环境后，直接使用随附的 CLI（`python "$IMAGE_GEN" ...`）。
- **不要**创建一次性运行脚本（例如 `gen_images.py`），除非用户明确要求自定义封装。
- **绝不要修改** `scripts/image_gen.py`。如果缺少什么，先询问用户，再做其他任何事情。
- 不要悄悄地从 CLI `gpt-image-2` 或内置 `image_gen` 降级到 CLI `gpt-image-1.5`；除非用户明确要求使用 `gpt-image-1.5`，否则要先询问。

## 默认值
- 模型：`gpt-image-2`
- 此 CLI 支持的模型系列：GPT Image 模型（`gpt-image-*`）
- 尺寸：`auto`
- 质量：`medium`
- 输出格式：`png`
- 默认单次输出路径：`output/imagegen/output.png`
- 背景：除非设置了 `--background`，否则不指定

## gpt-image-2 尺寸与模型指引

`gpt-image-2` 是新的 CLI 回退工作的默认模型。

- 将 `--quality low` 用于快速草稿、缩略图和快速迭代。
- 将 `--quality medium`、`--quality high` 或 `--quality auto` 用于最终素材、密集文本、图表、对身份特征敏感的编辑和高分辨率输出。
- 方形图像通常最快。使用 `--size 1024x1024` 生成快速方形草稿。
- 如果用户要求 4K 风格的输出，横向使用 `--size 3840x2160`，纵向使用 `--size 2160x3840`。
- 不要将 `--input-fidelity` 与 `gpt-image-2` 一起传入；此模型始终对图像输入使用高保真度。
- 不要将 `--background transparent` 与 CLI `gpt-image-2` 一起使用；除非用户明确要求使用 `gpt-image-1.5`，否则在使用该模型之前要先询问。

常用的 `gpt-image-2` 尺寸：
- `1024x1024`
- `1536x1024`
- `1024x1536`
- `2048x2048`
- `2048x1152`
- `3840x2160`
- `2160x3840`
- `auto`

`gpt-image-2` 尺寸约束：
- 最大边长 `<= 3840px`
- 两边均为 `16px` 的倍数
- 长边与短边之比 `<= 3:1`
- 总像素数介于 `655,360` 与 `8,294,400` 之间
- 总像素数超过 `2560x1440` 的输出属于实验性功能

快速草稿：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A product thumbnail of a matte ceramic mug on a stone surface" \
  --quality low \
  --size 1024x1024 \
  --out output/imagegen/mug-draft.png
```

最终 2K 横向：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A polished landing-page hero image of a matte ceramic mug on a stone surface" \
  --quality high \
  --size 2048x1152 \
  --out output/imagegen/mug-hero.png
```

4K 横向：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A detailed architectural visualization at golden hour" \
  --size 3840x2160 \
  --quality high \
  --out output/imagegen/architecture-4k.png
```

真透明回退请求：

除非用户明确要求使用 `gpt-image-1.5`，否则在使用此命令之前要先请求确认。

```bash
python "$IMAGE_GEN" generate \
  --model gpt-image-1.5 \
  --prompt "A clean product cutout on a transparent background" \
  --background transparent \
  --output-format png \
  --out output/imagegen/product-cutout.png
```

说明 CLI `gpt-image-2` 不支持 `background=transparent`，因此透明 CLI 输出需要使用经确认的 `gpt-image-1.5` 回退。

## 质量、输入保真度和蒙版（仅限 CLI 回退）
这些是显式的 CLI 控制项。它们不是内置 `image_gen` 工具的参数。

- `--quality` 适用于 `generate`、`edit` 和 `generate-batch`：`low|medium|high|auto`
- `--input-fidelity` **仅限编辑**，并按 `low|high` 校验；`gpt-image-2` 不支持它
- `--mask` **仅限编辑**

示例：

```bash
python "$IMAGE_GEN" edit \
  --model gpt-image-1.5 \
  --image input.png \
  --prompt "Change only the background" \
  --quality high \
  --input-fidelity high \
  --out output/imagegen/background-edit.png
```

蒙版说明：
- 对于多图编辑，重复传入 `--image` 标志。它们的顺序是有意义的，因此要在提示词中按索引和角色描述每张图像。
- 该 CLI 只接受一个 `--mask`。
- 图像和蒙版必须具有相同的尺寸和格式，且各自小于 50MB。
- 蒙版必须包含 alpha 通道。
- 如果提供了多张输入图像，蒙版应用于第一张图像。
- 蒙版处理由提示词引导；不要承诺精确到像素的蒙版边界。
- 尽可能使用 PNG 蒙版；该脚本以尽力而为的方式处理蒙版，除文件检查/警告外，不执行完整的预检验证。
- 在编辑提示词中重复不变项（`change only the background; keep the subject unchanged`（只更改背景；保持主体不变）），以减少漂移。

## 输出处理
- 将 `tmp/imagegen/` 用于临时 JSONL 输入或草稿文件。
- 将 `output/imagegen/` 用于最终输出。
- 除非传入 `--force`，否则目标文件已存在时重新运行会失败。
- `--out-dir` 会将单次输出的命名改为 `image_1.<ext>`、`image_2.<ext>`，依此类推。
- 除非你另行指定，否则缩小尺寸的副本使用默认后缀 `-web`。

## 常用配方

使用扩充字段生成：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A minimal hero image of a ceramic coffee mug" \
  --use-case "product-mockup" \
  --style "clean product photography" \
  --composition "wide product shot with usable negative space for page copy" \
  --constraints "no logos, no text" \
  --out output/imagegen/mug-hero.png
```

生成 + 同时写入一份缩小尺寸的副本，以便网页快速加载：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A cozy alpine cabin at dawn" \
  --size 1024x1024 \
  --downscale-max-dim 1024 \
  --out output/imagegen/alpine-cabin.png
```

并发生成多个提示词（异步批处理）：

```bash
mkdir -p tmp/imagegen output/imagegen/batch
cat > tmp/imagegen/prompts.jsonl << 'EOF'
{"prompt":"Cavernous hangar interior with a compact shuttle parked near the center","use_case":"stylized-concept","composition":"wide-angle, low-angle","lighting":"volumetric light rays through drifting fog","constraints":"no logos or trademarks; no watermark","size":"1536x1024"}
{"prompt":"Gray wolf in profile in a snowy forest","use_case":"photorealistic-natural","composition":"eye-level","constraints":"no logos or trademarks; no watermark","size":"1024x1024"}
EOF

python "$IMAGE_GEN" generate-batch \
  --input tmp/imagegen/prompts.jsonl \
  --out-dir output/imagegen/batch \
  --concurrency 5

rm -f tmp/imagegen/prompts.jsonl
```

说明：
- `generate-batch` 需要 `--out-dir`。
- generate-batch 需要 --out-dir。
- 使用 `--concurrency` 控制并行度（默认为 `5`）。
- JSONL 中支持按作业覆盖（例如 `size`、`quality`、`background`、`output_format`、`output_compression`、`moderation`、`n`、`model`、`out` 以及提示词扩充字段）。
- `--n` 为单个提示词生成多个变体；`generate-batch` 用于许多不同的提示词。
- 在批处理模式下，每个作业的 `out` 被视为 `--out-dir` 下的文件名。
- 对于请求的许多交付素材，为每个不同的素材提供一个提示词/作业，并尽可能使用语义化文件名。

## CLI 说明
- 支持的尺寸取决于模型。`gpt-image-2` 支持受约束的灵活尺寸；较早的 GPT Image 模型支持 `1024x1024`、`1536x1024`、`1024x1536` 或 `auto`。
- 真透明 CLI 输出要求 `output_format` 为 `png` 或 `webp`，且 `gpt-image-2` 不支持。
- 支持 `--prompt-file`、`--output-compression`、`--moderation`、`--max-attempts`、`--fail-fast`、`--force` 和 `--no-augment`。
- 此 CLI 面向 GPT Image 模型。不要假定较早的非 GPT 图像模型的行为在此适用。

## 另请参阅
- 回退 CLI 模式的 API 参数速查：`references/image-api.md`
- 两种顶层模式共用的提示词示例：`references/sample-prompts.md`
- 回退 CLI 模式的网络/沙箱说明：`references/codex-network.md`
- 内置优先的透明图像工作流：`SKILL.md`
