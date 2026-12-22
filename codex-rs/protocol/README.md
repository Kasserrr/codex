# codex-protocol

该 crate 定义 Codex CLI 所用协议的“类型”，既包括用于 `codex-core` 与 `codex-tui` 之间通信的“内部类型”，也包括与 `codex app-server` 配合使用的“外部类型”。

该 crate 应保持最少的依赖。

理想情况下，我们应避免在该 crate 中放入“实质性业务逻辑”，因为我们随时可以在其他 crate 中引入 `Ext` 风格的 trait 来为类型添加功能。
