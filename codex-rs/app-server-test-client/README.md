# App Server 测试客户端

运行并调用 `codex app-server` 的快速入门。

## 快速入门

在 `<reporoot>/codex-rs` 下运行。

```bash
# 1) Build debug codex binary
cargo build -p codex-cli --bin codex

# 2) Start websocket app-server in background
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  serve --listen ws://127.0.0.1:4222 --kill

# 3) Call app-server (defaults to ws://127.0.0.1:4222)
cargo run -p codex-app-server-test-client -- model-list
```

`send-message` 和 `send-message-v2` 会以交互方式处理 `request_user_input` 服务器请求。当 Codex 提问时，选择一个带编号的选项（如果提供了自由输入选项，也可以选 `o` 自行作答），客户端会发送响应并继续流式输出同一回合。

## 测试由 Codex 管理的 Amazon Bedrock 登录

`test-login --amazon-bedrock` 会初始化实验性的 app-server API，使用 Amazon Bedrock API 密钥发送 `account/login/start` 请求，并等待 `account/login/completed` 和 `account/updated` 通知。登录会替换当前的主凭据并设置 `model_provider = "amazon-bedrock"`，因此测试时请使用隔离的 `CODEX_HOME`。

```bash
export CODEX_HOME="$(mktemp -d)"
printf 'cli_auth_credentials_store = "file"\n' > "$CODEX_HOME/config.toml"

cargo build -p codex-cli --bin codex
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  test-login \
  --amazon-bedrock \
  --api-key "<BEDROCK_API_KEY>" \
  --region us-west-2
```

测试客户端会在出站请求日志中对 `apiKey` 脱敏。登录后，使用同一个 `CODEX_HOME` 启动一个全新的 Codex 进程，以验证它使用的是已持久化的受管凭据。

## 测试登出

`test-logout` 会初始化 app-server，发送 `account/logout` 请求，并等待随之产生的 `account/updated` 通知。它使用当前生效的 `CODEX_HOME`，因此测试凭据清理时请将其指向一个隔离的目录。

```bash
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  test-logout
```

## 测试插件分析

`plugin-analytics-smoke` 命令通过一条 app-server 连接，依次演练 `plugin/installed`、启用/禁用插件的配置写入，以及一次结构化的插件提及。分析数据会捕获到本地 JSONL 文件，不会发送到分析后端。模型回合使用回环地址上的 Responses API 服务器。

所选插件必须已在远端安装并启用，且当前 Codex 配置档案必须已通过身份验证。如果本地缓存是全新的，该命令会重试临时回合，直到已安装的远端插件包同步完成。

```bash
# Build a debug Codex binary; analytics capture is unavailable in release builds.
cargo build -p codex-cli --bin codex

cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  plugin-analytics-smoke \
  --plugin-id linear@openai-curated-remote
```

使用 `--capture-file /tmp/plugin-analytics.jsonl` 选择输出路径。该命令会验证 `codex_plugin_disabled`、`codex_plugin_enabled` 和 `codex_plugin_used` 事件各出现一次，并带有预期的本地和远端插件标识以及能力元数据。每个事件都在 `plugin_id` 中包含本地 ID，在 `remote_plugin_id` 中包含后端 ID。启用和禁用事件来自对临时配置的成功写入；该命令不会改变远端的启用状态。它会打印这些事件，并保留 JSONL 文件以供检查。它不会安装或卸载插件，也不会修改该配置档案的持久化配置。

### 测试远端安装和卸载分析

`plugin-analytics-mutation-smoke` 是一个需手动调用的线上冒烟测试。它会访问已配置的远端插件 API，并临时更改当前账户的插件安装状态。`cargo test`、`just test` 和 CI 都不会运行它。

请选择一个当前账户可用且当前未安装的远端插件。如果插件已安装，该命令会拒绝运行；否则它会安装插件、验证 `codex_plugin_installed`、卸载插件、验证 `codex_plugin_uninstalled`，并确认已恢复到原先的未安装状态。

这些变更事件在 `plugin_id` 中包含本地 Codex ID，在 `remote_plugin_id` 中包含后端 ID。

`--remote-plugin-id` 接受的是后端 ID，例如 `plugins~Plugin_...`，而不是本地的 `<plugin>@<marketplace>` ID。

```bash
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  plugin-analytics-mutation-smoke \
  --remote-plugin-id <REMOTE_PLUGIN_ID> \
  --confirm-account-mutation \
  --capture-file /tmp/plugin-mutation-analytics.jsonl
```

分析数据会走正常的排队、归约、批处理和序列化路径，但调试捕获目标会抑制分析数据的网络投递。该命令会打印以下最终状态之一：

- `PASS`：安装和卸载事件均已通过验证，且插件已卸载。
- `FAIL-CLEAN`：验证失败，但已恢复到原先的未安装状态。
- `FAIL-LOCAL-CACHE`：后端已卸载，但本地清理报告了错误。
- `FAIL-DIRTY`：清理失败，插件看起来仍处于已安装状态。
- `FAIL-UNKNOWN`：该命令无法验证最终的安装状态。

如果结果为未清理干净或不确定，请使用以下命令重试清理：

```bash
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  plugin-remote-uninstall \
  --remote-plugin-id <REMOTE_PLUGIN_ID> \
  --confirm-account-mutation
```

清理不需要分析捕获，也不需要调试版 Codex 二进制文件。当冒烟测试使用了全局 `--config` 覆盖项时，它打印出的恢复命令会保留这些覆盖项，使清理操作针对同一个后端和账户。

## 监视原始入站流量

初始化一条连接，然后打印每条入站 JSON-RPC 消息，直到你用 `Ctrl+C` 停止：

```bash
cargo run -p codex-app-server-test-client -- watch
```

## 测试线程重新加入行为

使用上文的命令构建并启动 app server。app-server 日志会写入 `/tmp/codex-app-server-test-client/app-server.log`

### 1) 获取线程 ID

至少创建一个会话线程（thread），然后列出线程：

```bash
cargo run -p codex-app-server-test-client -- send-message-v2 "seed thread for rejoin test"
cargo run -p codex-app-server-test-client -- thread-list --limit 5
```

从 `thread-list` 的输出中复制一个线程 ID。

### 2) 在回合进行中重新加入（两个终端）

终端 A：

```bash
cargo run --bin codex-app-server-test-client -- \
  resume-message-v2 <THREAD_ID> "respond with thorough docs on the rust core"
```

终端 B（在终端 A 仍在流式输出时）：

```bash
cargo run --bin codex-app-server-test-client -- thread-resume <THREAD_ID>
```
