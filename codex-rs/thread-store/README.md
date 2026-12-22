# 线程存储（Thread Store）

`codex-thread-store` 是 Codex 会话线程（thread）的存储边界。它定义了 `ThreadStore` trait，以及本地实现和内存实现。其他存储实现可以位于本仓库之外。

## 职责

- `ThreadStore::append_items` 是追加原始规范历史记录的 API。它不会从条目内容推断元数据。
- `ThreadStore::update_thread_metadata` 是唯一的线程元数据写入 API。无论调用方是在应用用户/API 发起的变更，还是在应用存储层之上从已追加历史记录推导出的事实，它都只接受同一种字面元数据补丁结构。
- `LiveThread` 是活跃会话持久化的首选 API。它拥有每个线程各自的元数据同步辅助组件，应用 rollout 持久化策略，追加规范历史记录，然后通过 `ThreadStore::update_thread_metadata` 发送元数据补丁。
- `ThreadManager` 通过同一个入口点路由已加载线程和冷线程的元数据变更。已加载线程使用其 `LiveThread`；冷线程则直接访问存储。
- `LocalThreadStore` 通过 `codex-rollout` JSONL 文件持久化历史记录，并在 SQLite 状态数据库可用时通过它持久化可查询的元数据。本地显式元数据变更还会维护 JSONL/名称索引的兼容性，使读取旧的或没有 SQLite 的本地存储仍能正常工作。
- `RolloutRecorder` 是本地 JSONL 写入器。它为 `ThreadStore::append_items` 写入已规范化的条目；对于活跃线程存储的追加操作，它不再决定元数据更新。
- `core/session` 创建或恢复 `LiveThread` 句柄，无需知道持久化由本地文件还是其他存储支撑。

## 方向

新的元数据观测语义应位于 `ThreadStore` 之上。存储层持久化显式的元数据字段，但原始历史记录追加仍然只涉及历史记录。
