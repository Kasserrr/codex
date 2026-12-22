<!-- zh-mirror source=codex-rs/ext/image-generation/imagegen_gif_description.md blob=c41a9dc637740096447a571411418eb2c32e2264 -->

GIF 指南：
- 仅将 imagegen 用于 2–16 帧的简单 GIF。对于更复杂的动画或超过 16 帧的情况，改用其他工具。
- 设置 `gif` 以请求 GIF 输出。使用 `{}` 采用默认值（9 帧，每帧 200 ms），或设置 `frame_count` 和 `frame_duration_ms`。
- 要编辑先前生成的 GIF，先检查它的各帧，然后创建一张精灵图（spritesheet），其单元格大小相等并按规则网格排列。通过 `referenced_image_paths` 传入该精灵图，并设置 `gif` 以生成新的 GIF。不要将 GIF 本身作为编辑输入传入。
