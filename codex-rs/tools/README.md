# codex-tools

`codex-tools` 是一个共享支持 crate，用于在 `codex-core` 之外构建、适配和执行模型可见的工具。

目前，该 crate 负责那些不再需要放在 `core/src/tools/spec.rs` 或 `core/src/client_common.rs` 中的、面向宿主的工具模型和辅助代码：

- 聚合宿主模型，例如 `ToolSpec`、`ConfiguredToolSpec`、`LoadableToolSpec`、`ResponsesApiNamespace` 和 `ResponsesApiNamespaceTool`
- 组装工具集时使用的宿主发现模型，包括可发现工具模型和插件安装请求（request-plugin-install）辅助代码
- 宿主适配器，例如 schema 清理、MCP/动态转换、code-mode 增强和图像细节（image-detail）规范化
- 共享的可执行工具契约，例如 `ToolExecutor`、`ToolCall` 和 `ToolOutput`

这次抽取是一项较长期迁移的第一步。目标不是一次性把整个 `core/src/tools` 搬进该 crate，而是以便于评审的增量逐步剥离可复用的部分，同时将对兼容性敏感的编排逻辑保留在 `codex-core` 中，直到周边边界准备就绪。

## 愿景

随着时间推移，该 crate 应当容纳由多个使用方共享的宿主侧工具机制，例如：

- 宿主可见的聚合工具模型
- 工具集规划和发现辅助代码
- 将 MCP 和动态工具适配为 Responses API 形态
- 不依赖 `codex-core` 的 code-mode 兼容垫片
- 多个 crate 需要的其他范围明确的宿主工具代码

相应的非目标同样重要：

- 不要过早地把 `codex-core` 的编排逻辑移到这里
- 不要把 `Session` / `TurnContext` / 审批流程 / 运行时执行逻辑引入该 crate，除非这些依赖已先拆分为稳定的共享接口
- 不要把该 crate 变成堆放无关辅助代码的杂物袋

## 迁移方式

预期的迁移形态是：

1. 将由扩展负责的可执行工具编写工作保留在 `codex-extension-api` 中。
2. 当宿主侧的规划/适配辅助代码不再需要与 `codex-core` 耦合时，将其移到这里。
3. 在更新下游调用点期间，将对兼容性敏感的适配器留在 `codex-core` 中。
4. 只有在 crate 边界清晰且可独立测试之后，才抽取更高层的宿主基础设施。

## Crate 约定

该 crate 从一开始就应采用比 `core/src/tools` 更严格的结构，以便日后易于扩展：

- `src/lib.rs` 应保持仅包含导出。
- 业务逻辑应放在具名模块文件中，例如 `foo.rs`。
- `foo.rs` 的单元测试应放在同级的 `foo_tests.rs` 中。
- 实现文件应按如下方式接入测试：

```rust
#[cfg(test)]
#[path = "foo_tests.rs"]
mod tests;
```

如果该 crate 开始积累需要 `codex-core` 运行时状态的代码，这就表明应当先重新审视抽取边界，再向这里添加更多内容。
