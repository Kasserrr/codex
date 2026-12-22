# codex-api

面向 Codex/OpenAI API 的类型化客户端，构建于 `codex-client` 中的通用传输层之上。

- 承载 Responses 及相关 Codex API 的请求/响应模型和请求构建器。
- 负责提供方配置（基础 URL、请求头、查询参数）、认证头注入、重试调优以及流空闲设置。
- 将 SSE 流解析为 `ResponseEvent`/`ResponseStream`，包括速率限制快照和 API 特有的错误映射。
- 作为供 `codex-core` 使用的线路协议层；认证刷新和业务逻辑由更高层处理。

## 核心接口

本 crate 的公共接口刻意保持小而统一：

- **Responses 端点**

  - 输入：
    - `ResponsesApiRequest`：请求体（`model`、`input`、`tools`、`parallel_tool_calls`、推理/文本控制项）。
    - `ResponsesOptions`：传输/请求头相关事项（`conversation_id`、`session_source`、`extra_headers`、`compression`、`turn_state`）。
  - 输出：由 `ResponseEvent` 组成的 `ResponseStream`（两者均从 `common` 重新导出）。

- **记忆摘要端点**
  - 输入：`MemorySummarizeInput`（重新导出为 `codex_api::MemorySummarizeInput`）：
    - `model: String`。
    - `raw_memories: Vec<RawMemory>`（为保持线路兼容，序列化为 `traces`）。
      - `RawMemory` 包含 `id`、`metadata.source_path` 和规范化后的 `items`。
    - `reasoning: Option<Reasoning>`。
  - 输出：`Vec<MemorySummarizeOutput>`。
  - `MemoriesClient::summarize_input(&MemorySummarizeInput, extra_headers)` 封装了 JSON 编码以及重试/遥测的接线。

所有 HTTP 细节（URL、请求头、重试/退避策略、SSE 分帧）都封装在 `codex-api` 和 `codex-client` 中。调用方使用协议类型构造提示词/输入，并处理由 `ResponseEvent` 组成的类型化流或其他端点特有的响应值。
