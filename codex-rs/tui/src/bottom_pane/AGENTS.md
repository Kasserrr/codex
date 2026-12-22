# TUI 底部窗格（状态机）

更改本文件夹中的 paste-burst 或 chat-composer 状态机时，请保持文档同步：

- 更新相关的模块文档（`chat_composer.rs` 和/或 `paste_burst.rs`），使其始终是对当前行为的可读的、自顶向下的说明。
- 保持实现与 docstring 一致，除非分歧是有意为之且已写入文档。

实用检查：

- 编辑之后，快速核对文档是否只提及代码中实际存在的 API/行为（尤其是 Enter/换行路径和 `disable_paste_burst` 语义）。
