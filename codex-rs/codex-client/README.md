# codex-client

构建在 `codex-http-client` 之上的更高层请求策略，不感知任何 Codex/OpenAI API。

- 提供重试工具（`RetryPolicy`、`RetryOn`、`run_with_retry`、`backoff`），调用方可将其接入一元调用和流式调用。
- 提供 `sse_stream` 辅助函数，将字节流转换为原始 SSE `data:` 帧，支持空闲超时，并会将流错误向上暴露。
- 定义供更高层客户端使用的请求遥测回调。
- 暂时重新导出底层 HTTP 类型，以便使用方逐步迁移到 `codex-http-client`。
