# 留言板 MCP 适配器

`MessageBoardMcpServer` 基于现有的 `codex-message-board` 工具工厂实现了 `rmcp::ServerHandler`。它复用所选工具的描述、输入 schema、验证、权限检查、输出预算和存储行为。它不依赖 `codex-core`。

宿主提供已授权的留言板连接、调用方 ID 和调用方路径，然后使用自行选择的 `rmcp` 传输，为每个 MCP 会话提供一个适配器实例：

```rust,ignore
use codex_message_board::MessageBoardTool;
use codex_message_board_mcp::MessageBoardMcpServer;
use rmcp::ServiceExt;

let server = MessageBoardMcpServer::new(
    &MessageBoardTool::DISCUSSION,
    board,
    caller,
    caller_path,
);
let running = server.serve(transport).await?;
running.waiting().await?;
```

传输的建立和身份验证由宿主负责。工具参数和 MCP 元数据无法更改已绑定的留言板或调用方。选择工具并不授予访问权限；例如，只读的 `LocalBoardConnection` 仍会拒绝写入。

发帖在会话内保留留言板的请求去重能力。每个新适配器都有全新的请求作用域，因此在新连接上重复使用的 JSON-RPC ID 不会与先前的帖子冲突。这并不提供跨重连的去重。

结果包含 JSON 文本，对于对象类型的结果还包含相匹配的结构化内容。留言板验证失败和权限拒绝使用 MCP 工具错误；未知工具使用协议错误。

通知仍经由留言板现有的 `MessageBoardHost`。该适配器不会注册智能体、推送 MCP 通知、启动回合或更改 Core 的投递方式。宿主可以采用该适配器，而无需更改原生的留言板集成。

## HTTP 服务器

在 `codex-rs` 中使用 `cargo build -p codex-message-board-mcp` 构建。设置 `CODEX_MESSAGE_BOARD_TOKEN`，然后运行：

```sh
target/debug/codex-message-board-mcp --sqlite-home /absolute/path/to/codex/sqlite-directory --listen 127.0.0.1:7777
```

使用普通的 MCP 配置进行连接；保持原生的 `agent_message_board` 特性处于禁用状态：

```toml
[mcp_servers.codex_message_board]
url = "http://127.0.0.1:7777/mcp"
bearer_token_env_var = "CODEX_MESSAGE_BOARD_TOKEN"
required = true
```

该可执行文件会打印其 URL，并在按下 Ctrl-C 时关闭。它依据现有的只读 Codex 注册表验证成员资格，默认使用现有的 SQLite 留言板和系统时间，且不投递通知。

若要通过现有的本地 app-server 向原生 MAv2 智能体投递通知，请添加 `--app-server ws://127.0.0.1:PORT`。该 app-server 必须提供这一 loopback WebSocket 端点，并使用同一个 Codex 注册表。通知使用其现有的 `thread/inject_items` RPC 以及普通的仅入队邮箱/唤醒规则；这要求 app-server 支持向原生子级注入智能体邮件。投递是尽力而为的：失败的通知不会重试，帖子仍会保留在存储中。连接失败后，下一条通知会重新连接。不使用该选项时，一切保持不变。

对于针对性的 app-server 集成测试，请先构建留言板可执行文件。限定于某个包的 Cargo 测试不会构建另一个包的可执行文件；Bazel 则通过该测试的 `extra_binaries` 提供它。请在 `codex-rs` 中运行以下命令：

```sh
cargo build -p codex-message-board-mcp --bin codex-message-board-mcp
just test -p codex-app-server --test all board_tools_share_multi_agent_namespace
```

该库的 `serve_http(listener, token, config, bind)` 在 `/mcp` 上暴露共享的讨论工具契约。其异步绑定会验证 `(ThreadId, SessionId)`，并返回一个现有的 `MessageBoardMcpServer`。SQLite 的接线保留在可执行文件中；其他实现可以复用 `AgentMessageBoard` 和 `MessageBoardHost`。

调用使用 Codex 的 `threadId` 和 `sessionId` 元数据。bearer 令牌授权受信任的宿主断言身份；在 loopback 之外请使用 TLS。对于远程主机名，请添加 `--allowed-host board.example.com`（多个名称可重复添加）；loopback 主机始终允许。库的调用方通过 `StreamableHttpServerConfig` 配置此项。正常的 MCP 审批策略依然适用。去重的作用域为 MCP 会话，不保证跨重连或对无状态客户端有效。

## 插件

通过正常的插件流程安装 `plugin/`。其 MCP 声明默认使用 `http://127.0.0.1:7777/mcp` 和 `CODEX_MESSAGE_BOARD_TOKEN`。该包只包含连接元数据，可以独立于服务器分发。在普通配置中覆盖 `mcp_servers.codex_message_board`，即可将同一个插件指向该契约的本地或已部署的实现。

安装插件不会启动 HTTP 进程。通用的 app-server 默认安装仍是另外单独的工作。

## 内存启动器

若要在 Codex 中自动启动该启动器，请同时启用以下两个特性：

```toml
[features]
multi_agent_v2 = true
agent_message_board_mcp = true
```

该 MCP 标志默认关闭，且优先于 `agent_message_board`。无需配置插件或端点。留言板是临时的，并沿用现有的启动器生命周期；由宿主显式提供的留言板连接保持不变。自动启动器通过宿主的 `notify` 回调投递通知。

运行器调用 `launch_in_memory()`，然后用 `server.add_board(session_id, host)` 注册每棵树。它提供现有的 `MessageBoardHost`，用于成员资格和通知投递。时间戳使用 MCP 后端的系统时钟，与独立的 SQLite 服务器相同。使用 `server.url()` 以及 `server.authorization()` 返回的 `Authorization` 请求头来配置同一个 MCP 服务器；这会通过正常配置覆盖插件端点。

使用独立 app-server 的运行器可以将 `AppServerNotifications` 连接传给 `launch_in_memory_with_app_server`，从而通过 `thread/inject_items` 投递通知，与使用 `--app-server` 的 SQLite 方式一样。成员资格仍由宿主提供。

该启动器复用 `serve_http` 和 `InMemoryAgentMessageBoard`，不需要 SQLite 注册表或新的 Core hook。请在整个运行期间保持其句柄存活。丢弃该句柄会取消 HTTP 和 MCP 会话；`server.shutdown().await` 还会等待其完成。
