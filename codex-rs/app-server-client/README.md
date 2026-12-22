# codex-app-server-client

供对话式 CLI 界面使用的共享进程内 app-server 客户端：

- `codex-exec`
- `codex-tui`

## 用途

本 crate 集中管理进程内 `codex-app-server` 运行时的启动与生命周期，使各 CLI 客户端无需重复实现：

- app-server 引导与 initialize 握手
- 内存中的请求/事件传输连接
- 围绕调用方提供的启动身份进行生命周期编排
- 优雅关闭行为

## 启动身份

调用方在启动该门面（facade）时，需显式传入 app-server 的 `SessionSource` 和 initialize 的 `client_info.name`。

这样可使线程元数据（例如 `thread/list` 和 `thread/read` 中的元数据）与发起它的运行时保持一致，同时不会把 TUI/exec 专属策略固化到共享客户端层。

## 传输模型

进程内路径使用带类型的通道：

- 客户端 -> 服务端：`ClientRequest` / `ClientNotification`
- 服务端 -> 客户端：`InProcessServerEvent`
  - `ServerRequest`
  - `ServerNotification`
  - `LegacyNotification`

外部传输边界（stdio/websocket）仍使用 JSON 序列化，但进程内热路径是带类型的。

带类型的请求在内部仍通过 JSON-RPC 结果信封接收 app-server 响应。这是有意为之：进程内路径旨在消除进程边界的同时保留 app-server 语义，而不是引入第二套响应契约。

## 引导行为

客户端门面启动的是一个已完成初始化的进程内运行时，但线程引导仍遵循正常的 app-server 流程：

- 调用方发送 `thread/start` 或 `thread/resume`
- app-server 立即返回带类型的响应
- 更丰富的会话元数据可能稍后以 `SessionConfigured` 旧版事件的形式到达

因此，TUI 和 exec 等界面可能需要一个短暂的引导阶段，用于将启动响应数据与后续事件进行协调。

## 背压与关闭

- 命令队列和内嵌运行时保持有界，默认使用 `DEFAULT_IN_PROCESS_CHANNEL_CAPACITY`。
- 门面的本地消费者事件队列是无界的，并保留通知顺序。这样，当调用方等待某个请求时，worker 仍可持续排空有界运行时，避免未读通知阻塞该请求的响应。
- `shutdown()` 执行有时限的优雅关闭，超时后则强制中止。
