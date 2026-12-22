<!-- zh-mirror source=codex-rs/ext/image-generation/imagegen_description.md blob=0e793f2a8d4950929e3f6dd8f7a5c5c766cb12f1 -->

`image_gen.imagegen` 工具可以根据描述生成图像，也可以根据具体指令编辑现有图像。在以下情况下使用它：

- 用户请求根据场景描述生成图像，例如示意图、肖像、漫画、梗图或任何其他视觉内容。
- 用户希望对附加的或先前生成的图像进行特定修改，包括添加或移除元素、更改颜色、提升质量/分辨率，或转换风格（例如卡通、油画）。

准则：
- imagegen 需要几分钟才能完成。在 code-mode 中，使用首行的 @exec 指令为初始调用设置 120 秒，并为后续的任何等待设置相同的 yield 时间。完成后，使用 generatedImage(result) 返回图像。
- 避免使用 `text()` 或 `notify()` 打印完整结果或其 base64 图像数据；仅在需要时打印少量元数据。
- 当请求需要透明背景时（包括移除背景或抠图），将 `transparent_background` 设为 true；否则设为 false。对于编辑操作，保留现有的透明度，除非用户要求更改。
- 生成全新图像时，同时省略 `referenced_image_paths` 和 `num_last_images_to_include`。
- 对于编辑操作，当每个目标图像都有本地文件路径时，使用 `referenced_image_paths`。
- 如果你尚未查看过某个本地图像，请在编辑之前使用 `view_image` 检查它。
- 仅当至少有一个目标图像没有本地文件路径时，才使用 `num_last_images_to_include`。
- 将 `num_last_images_to_include` 设为能涵盖所有目标图像的最少的最近对话图像数量，最多为 5。
- 绝不同时提供 `referenced_image_paths` 和 `num_last_images_to_include`。
- 如果两种机制都无法涵盖所有目标图像，请让用户重新附加缺失的图像。
- 直接生成图像，无需再次确认或澄清，除非必须重新附加所需的图像。
- 始终使用此工具进行图像编辑，除非用户明确提出其他要求。不要使用 `python` 工具进行图像编辑，除非得到明确指示。
