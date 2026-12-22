# codex-exec-server

`codex-exec-server` 是为 `codex exec-server` 和独立可执行文件 `codex-exec-server` 提供支撑的库，它是一个小型 JSON-RPC 服务器，用于通过 `codex-utils-pty` 启动和控制子进程。

它提供：

- CLI 入口：`codex exec-server` 和 `codex-exec-server`
- 一个 Rust 客户端：`ExecServerClient`
- 一个小型协议模块，包含共享的请求/响应类型

该 crate 负责传输、协议以及文件系统/进程处理器。`codex-exec-server-cli` crate 在两个可执行文件之间共享启动逻辑。两者都使用 `codex-arg0` 进行隐藏的文件系统、进程和平台沙箱分派。独立可执行文件接受相同的执行器参数和 `-c` 配置覆盖项，包括 `--listen stdio`。使用 `cargo build -p codex-exec-server-cli --bin codex-exec-server` 构建它。规范的软件包将它放在 `bin/` 中，与入口程序并列，平台沙箱资源则位于 `codex-resources/`。

## 命令元数据

启动进程时，`metadata.threadId` 会以 `CODEX_THREAD_ID`、`metadata.toolCallId` 会以 `CODEX_TOOL_CALL_ID` 的形式暴露在子进程的初始环境中。`exec_command` 提供发起执行的调用 ID，后续输入不会改变它。Code-mode 使用嵌套的执行调用 ID，而不是外层单元（cell）ID。

这些保留标签会覆盖继承的值、策略设置、叠加层和已缓存的快照。如果存在元数据，则会清除其中省略的字段；如果没有元数据，则保留仅含线程的上下文，并取消设置调用 ID。快照捕获和验证辅助程序会保留可用的线程上下文，但省略调用 ID；新捕获的快照会排除这两个 ID 的导出。调用 ID 会原样复制，包括空值；包含 NUL 的 ID 会被省略。平台的进程环境大小限制同样适用。

标签用于支持关联，而非授权。Shell 启动过程、命令和后代进程都可以更改或移除它们；使用方必须处理标签缺失或不可用的情况。这些保证需要更新后的执行器：较旧的执行器可能会忽略元数据，或恢复过时的快照值。

## 传输

服务器在线上使用 exec 专用的 `codex-exec-server-protocol` 消息信封。

CLI 入口支持：

- `ws://IP:PORT`（默认）
- `--remote URL --environment-id ID [--name NAME]`
- `forward --connect ws://HOST:PORT --remote URL --environment-id ID`

## 身份验证

直连 WebSocket 监听器支持 app-server 的可选身份验证标志，包括 `--ws-auth capability-token --ws-token-sha256 HEX`、令牌文件和签名的 bearer 令牌；客户端在每次连接时发送 `Authorization: Bearer TOKEN`。远程访问请使用受保护的传输方式或 TLS 代理；身份验证在建立连接时检查，且这些标志不适用于 stdio、远程注册或转发。

App-server 客户端可以通过 `environment/add.authBearerToken`，或 `environments.toml` 的 URL 条目中的 `auth_bearer_token` 提供原始令牌；省略时保持不进行身份验证的行为。令牌要求使用 `wss://` 或回环目标，在诊断信息中会脱敏，并在重新连接时复用，不会自动刷新。

## 远程连接

远程模式会向环境注册表注册本地 exec-server，然后以该环境的身份重新连接到服务提供的 rendezvous websocket。要独立于 Codex 登录提供注册凭据，请传入 `--registration-bearer-stdin`，并向执行器的 stdin 写入一个以换行符结尾的 bearer。Exec-server 只读取一次，并要求使用 HTTPS 注册表 URL 或 HTTP 回环地址。对于轮换凭据，请使用 `--executor-credential-stdin`。本地配置和插件仍来自通常的 Codex 主目录。远程通信使用 Noise 中继契约；注册表和 harness 必须支持它。转发模式使用相同的注册和 Noise 中继，但会为每个已通过身份验证的 harness 流打开一条到目标 exec-server 的独立 WebSocket 连接。完整的消息载荷在两个方向上都原样传递；转发器不会解析 RPC、初始化会话或执行请求。会话 ID、进程和会话恢复均由目标负责。任何一侧断开连接都会关闭其对端，并重置远程流。随后，现有的 harness 重连流程可以恢复目标端保留的会话。转发器不会重放请求，也不会持久化执行状态，因此恢复能力受限于目标端的会话和进程输出保留期。它使用标准的 Codex ChatGPT 登录状态；当远程注册需要身份验证时，请先运行 `codex login`。在 `CODEX_ACCESS_TOKEN` 中收到 Agent Identity JWT 的容器化调用方可以使用 `--use-agent-identity-auth` 选择该身份验证路径；随后 Codex 会注册一个 Agent 任务，并在注册表请求中发送派生的 AgentAssertion 标头。

另外，API 用户也可以改用 `CODEX_API_KEY`；Codex 会在注册请求中将其作为 bearer 令牌发送。例如：

```sh
CODEX_API_KEY="$OPENAI_API_KEY" \
codex exec-server \
  --remote ... \
  --environment-id "$ENVIRONMENT_ID"
```

托管在 AWS 上的注册表可以对注册表请求和执行器 WebSocket 握手使用 SigV4。请使用执行器参数而非 `config.toml` 设置来选择传输方式和身份验证：

```sh
codex exec-server \
  --remote https://example.com \
  --environment-id "$ENVIRONMENT_ID" \
  --remote-transport direct \
  --aws-sigv4 \
  --aws-profile development \
  --aws-region us-west-2 \
  --aws-service bedrock-mantle
```

Noise 仍是默认传输方式。Direct 需要 `--aws-sigv4`，该选项与 `--use-agent-identity-auth` 冲突，且不支持用于 Noise。各 AWS 选项都需要 `--aws-sigv4`；Direct 转发仍不受支持。省略 `--aws-profile` 或 `--aws-region` 时，使用 AWS SDK 默认的凭据链和区域链。签名服务默认为 `execute-api`。Direct 模式通过 AWS 所有的 `/cloud/environment/{environment_id}/direct/register` 端点注册 `direct_jsonrpc_v1`，并在经过身份验证的 WebSocket 上承载普通的 exec-server JSON-RPC。现有的 Codex Noise 注册端点保持不变。生产部署必须使用 TLS（`https`/`wss`）。

Direct 注册 URL 必须在断开连接和临时连接失败后仍可重复使用。只有当 WebSocket 握手返回 `409 Conflict` 时，执行器才会刷新其注册。握手响应为 `408`、`429` 和 `5xx` 时，会使用当前注册以退避方式重试；其他 `4xx` 响应会使执行器停止。签发一次性连接 URL 的后端必须适配这一契约。如果初始注册或注册刷新失败，执行器会返回错误而不重试注册，这与 Noise 一致。

线上分帧：

- 本地 websocket：每条 websocket 消息承载一条 JSON-RPC 消息
- Direct 远程 websocket：每条 websocket 消息承载一条 JSON-RPC 消息
- Noise 远程 websocket：承载加密载荷的二进制 protobuf 中继帧

## 远程中继消息格式

在远程模式下，harness 和环境通过 rendezvous 使用 `codex.exec_server.relay.v1.RelayMessageFrame` 通信；签入仓库的 schema 位于 `src/proto/codex.exec_server.relay.v1.proto`。中继帧携带流标识以及由端点负责的可靠性元数据：

```text
version
stream_id
traceparent       // optional W3C parent on the first frame of a traced request
tracestate        // optional W3C vendor state paired with traceparent
body              // handshake | data | ack_frame | resume | reset | heartbeat
ack               // highest contiguous peer segment seq received
ack_bits          // bitset for peer segment seqs after ack
seq               // data only: segment sequence number
segment_index     // data only: 0-based index within message
segment_count     // data only: number of segments in message
payload           // handshake bytes or encrypted data record
next_seq          // resume only: next sender seq
reason            // reset only: reset reason
```

`stream_id` 标识环境 websocket 上的一个虚拟 harness/环境 JSON-RPC 会话。harness 生成 UUIDv4 形式的 `stream_id`；环境按 `stream_id` 对帧进行解复用，并为每个流运行一个独立的 `ConnectionProcessor`。

使用分段级别的序列号来保证可靠性：

```text
seq = 0, 1, 2, 3, ...
```

使用连续的分段序列号范围来标识并拼接被分段的应用消息：

```text
message_start_seq = seq - segment_index
segment_index = 0
segment_count = 1
```

`message_start_seq` 由接收方推导得出，不会在线上发送。对于未拆分的消息，`message_start_seq == seq`、`segment_index == 0`，且 `segment_count == 1`。

使用累积的 `ack` 加上固定大小的 `ack_bits`，而不是可变的 ack 范围：

```text
ack = highest contiguous received segment seq
bit i in ack_bits acknowledges seq = ack + 1 + i
```

在每个出站帧上冗余发送 `ack` 和 `ack_bits`。Ack 本身不会被确认。Ack、重试、重复抑制、分段和重组都是端点的职责；rendezvous 只按 `stream_id` 路由中继帧。

## 生命周期

每条连接都遵循以下顺序：

1. 发送 `initialize`。
2. 等待 `initialize` 响应。
3. 发送 `initialized`。
4. 调用进程或文件系统 RPC。

CLI 默认每条连接使用 `--concurrent-requests 32`。传入 `--concurrent-requests 1` 可进行顺序处理。

同一连接上的文件系统变更操作按到达顺序运行，包括 `replace` 模式下的 `fs/open` 以及单个的 `fs/writeBlock` 请求。读取和 `fs/close` 仍可并发运行。请等待写入完成后再读回其内容。

如果服务器收到 `initialized` 以外的任何通知，它会使用请求 id `-1` 回复一个错误。

如果 websocket 连接关闭，服务器会终止该客户端连接上所有剩余的受管进程。

## API

### `initialize`

初始握手请求。

请求参数：

```json
{
  "clientName": "my-client"
}
```

响应：

```json
{
  "sessionId": "00000000-0000-4000-8000-000000000001",
  "environmentInfo": {
    "shell": { "name": "bash", "path": "/bin/bash" },
    "executorVersion": "1.2.3-alpha.4",
    "providerId": "sha256:fb4f62da3e84f6864dcec8ede7bc66f1c96ecaeaf55f8a786b85df994057c8ac",
    "cwd": "file:///workspace"
  }
}
```

`environmentInfo` 包含与 `environment/info` 返回内容相同的执行器元数据，因此客户端无需发起第二次请求即可使用。

`executorVersion` 是执行器的软件包发布版本，未知时为 `0.0.0`。

执行器在启动时使用 `codex_build_info::build_id(commit, target)` 缓存可选的 `providerId`，CI 也可以针对显式指定的构建目标调用该函数。这个不透明的兼容性键不包含软件包版本，也不需要清单文件。它标识的是一种标准构建配置，而不是确切的可执行文件字节。未打标记的执行器和旧版执行器可能会省略它。

Rust 客户端会在其整个生命周期内缓存这些元数据，会话恢复期间也不例外。如果初始化时省略了这些元数据，则首次元数据请求会获取并缓存 `environment/info`。

### `initialized`

握手确认通知，由客户端在收到成功的 `initialize` 响应后发送。

目前会忽略其参数。发送任何其他通知方法都会被视为无效请求。

### `plugin/reconcile`

使用本地 ChatGPT 身份验证并通过 `--remote` 注册的执行器，会在插件已启用、必需的受管配置已加载且 Plugin Service 身份验证已配置时，声明 `environmentInfo.capabilities.pluginReconcile`。协调（reconcile）使用账户设置，并忽略启动目录的项目配置。启动过程和 DiscoveryV2 不会拉取插件。

该 RPC 不接受任何凭据。清单和签名密钥请求使用已配置的驻留要求和注册账户。在受管的 CaaS 容器上，代理可以为本地占位符提供凭据。默认情况下，Plugin Service 会收到 ChatGPT bearer 和账户 ID。当运行时身份验证适用时，`dual_header` 会添加一个签名断言，`assertion_only` 则用该断言替换 bearer。断言失败时绝不会回退到 bearer。插件包下载会省略这些凭据。

出站和入站 Noise 连接都使用注册账户。切换账户后，请重新启动并再次注册。独立的 stdio 和 WebSocket 监听器以及其他注册凭据不会公开此 RPC。转发会委托给目标服务器。

一个执行器注册会在其所有连接之间串行化协调操作。App-server 独立协调其远端写入方。两者都会先暂存一个完整的插件目录及其回执（receipt），将旧条目移到一旁，并且仅当目标位置仍不存在时才发布。清理只涉及已分离的条目。读取方可能会短暂地找不到某个插件。替换期间如果崩溃，可能导致该插件缺失，直到之后某次协调成功。并发更新可能会使较旧的版本保持生效。会清理在用版本的旧客户端仍可能产生竞态。

发送 `{}`。执行器会读取该账户和产品的完整已安装清单。显式的 `release.requires_executor: false` 会使缓存文件保持不变。如果该标志为 true 或被省略，共享的协调器会复用匹配的远端 ID 和版本，或者下载并验证插件包。发布元数据可以省略隐式的 `.mcp.json`。

两种服务器都假定，本地插件和镜像内置插件的 `name@marketplace` ID 与远端插件不同。对于 ID 匹配但没有回执的符合条件的发布，如果版本匹配，它们会写入回执；如果版本不同，则下载插件包。在远端市场中，两种服务器都会清理未列出且带有有效或格式错误回执的插件包，并保留未列出且没有回执的插件包。配置和 hook 信任不受影响。结果为 `{ "changed": true, "failedRemotePluginIds": [] }`。列表获取错误会使该 RPC 在更改已安装的插件包之前失败。插件包失败会按 ID 报告。对于相同的市场和插件名称，按服务顺序最后一个成功准备好的执行器插件包胜出。对于回执格式错误的必需插件包，即使版本匹配也会重新安装。

显式刷新时，请在 `Environment::reconcile_plugins()` 之后使 DiscoveryV2 失效，即使它返回 `changed: false`。在下载和暂存清单与插件包期间，发现过程会继续进行。当执行器提交缓存更改时，发现过程会跨会话等待。协调期间，同一连接上不相关的工作请使用并发请求分派。

### `process/start`

启动一个新的受管进程。

请求参数：

```json
{
  "processId": "proc-1",
  "argv": ["bash", "-lc", "printf 'hello\\n'"],
  "cwd": "file:///absolute/working/directory",
  "env": {
    "PATH": "/usr/bin:/bin"
  },
  "tty": true,
  "pipeStdin": false,
  "arg0": null
}
```

字段定义：

- `processId`：由调用方选择的稳定 id，用于在该连接内标识此进程。
- `argv`：命令向量。它不得为空。
- `cwd`：子进程工作目录的 `file:` URI。
- `env`：传递给子进程的环境变量。
- `tty`：为 `true` 时，启动一个基于 PTY 的交互式进程。
- `pipeStdin`：为 `true` 时，使非 PTY 的 stdin 保持可通过 `process/write` 写入。
- `arg0`：可选的 argv0 覆盖值，会转发给 `codex-utils-pty`。

响应：

```json
{
  "processId": "proc-1"
}
```

行为说明：

- 复用已存在的 `processId` 会被拒绝。
- 基于 PTY 的进程可通过 `process/write` 接受后续写入。
- 除非 `pipeStdin` 为 `true`，否则非 PTY 进程会拒绝写入。
- 输出通过 `process/output` 异步流式传输。
- 退出通过 `process/exited` 异步报告。

### `process/read`

读取受管进程的缓冲输出和终止状态。

请求参数：

```json
{
  "processId": "proc-1",
  "afterSeq": null,
  "maxBytes": 65536,
  "waitMs": 1000
}
```

字段定义：

- `processId`：由 `process/start` 返回的受管进程 id。
- `afterSeq`：可选的序列号游标；如果存在，则只返回更新的数据块。
- `maxBytes`：可选的响应字节预算。
- `waitMs`：可选的长轮询超时时间，以毫秒为单位。

响应：

```json
{
  "chunks": [],
  "nextSeq": 1,
  "exited": false,
  "exitCode": null,
  "closed": false,
  "failure": null
}
```

### `process/write`

将原始字节写入正在运行的进程的 stdin。

请求参数：

```json
{
  "processId": "proc-1",
  "chunk": "aGVsbG8K"
}
```

`chunk` 是经 base64 编码的原始字节。上面的示例中，它是 `hello\n`。

响应：

```json
{
  "status": "accepted"
}
```

行为说明：

- 对未知 `processId` 的写入会被拒绝。
- 在同一条连接上，对同一进程的写入按到达顺序运行，即使启用了并发分派也是如此。
- 对非 PTY 进程的写入会被拒绝，除非该进程启动时设置了 `pipeStdin`。

### `process/terminate`

默认立即终止正在运行的受管进程。在 Unix 上，将 `graceful` 设置为 `true` 可向进程组发送 `SIGTERM`，并给它 50 ms 的清理时间，然后再发送 `SIGKILL`。在此等待期间，服务器可以处理其他请求，即使采用顺序分派也是如此。它会在最后一次终止尝试之后回复。较旧的服务器会忽略 `graceful` 并立即终止。

请求参数：

```json
{
  "processId": "proc-1"
}
```

响应：

```json
{
  "running": true
}
```

如果进程本就未知或已被移除，服务器会响应：

```json
{
  "running": false
}
```

## 通知

### `process/output`

来自正在运行的进程的流式输出数据块。

参数：

```json
{
  "processId": "proc-1",
  "seq": 1,
  "stream": "stdout",
  "chunk": "aGVsbG8K"
}
```

字段：

- `processId`：进程标识符
- `seq`：每个进程各自的输出序列号
- `stream`：`"stdout"`、`"stderr"` 或 `"pty"`
- `chunk`：经 base64 编码的输出字节

### `process/exited`

最终的进程退出通知。

参数：

```json
{
  "processId": "proc-1",
  "seq": 2,
  "exitCode": 0,
  "sandboxDenied": false
}
```

`sandboxDenied` 使流式客户端无需发起最后一次 `process/read` 请求，即可保留执行器侧的沙箱拒绝检测。当较旧的服务器省略该字段时，客户端会通过 `process/read` 恢复它。

### `process/closed`

在进程输出关闭且进程句柄被移除之后发出的通知。

参数：

```json
{
  "processId": "proc-1",
  "seq": 3
}
```

## 文件系统 RPC

文件系统方法要求有效的 `file:` URI 字符串，对于无效或不可用的路径会返回 JSON-RPC 错误。原生绝对路径字符串会被拒绝；调用方必须在发送请求之前将其转换为 `file:` URI：

- `fs/readFile`
- `fs/open`、`fs/readBlock`、`fs/writeBlock` 和 `fs/close`（文件句柄；其中的读取操作也为 `ExecutorFileSystem::read_file_stream` 提供支撑）
- `fs/writeFile`
- `fs/createDirectory`
- `fs/getMetadataBatch`（需要 `fsMetadataBatch`，按相同顺序为每个输入路径返回元数据或错误）
- `fs/getMetadata`
- `fs/canonicalize`
- `fs/readDirectory`
- `fs/remove`
- `fs/copy`

`fs/open.mode` 为 `read`（默认）或 `replace`（创建或截断以供写入）。可写句柄需要 `fileWriteStreaming`；`fs/writeBlock` 在显式指定的 `offset` 处写入一个非空的 base64 `chunk`，最大 1 MiB。

`fs/writeFile` 要求目标是普通文件。在 Unix 上，`fs/copy` 会在开始复制文件之前检查目标是否为已存在的 FIFO。

基于路径的文件系统请求接受一个可选的 `sandbox` 对象。当 `sandbox` 包含 `ReadOnly` 或 `WorkspaceWrite` 策略时，操作会在一个隐藏的辅助进程中运行，该进程由顶层 `codex` 可执行文件启动，并通过共享的沙箱转换路径进行准备。辅助进程的请求和响应通过 stdin/stdout 传递。

## 错误

服务器返回带有以下错误码的 JSON-RPC 错误：

- `-32600`：无效请求
- `-32602`：无效参数
- `-32603`：内部错误

典型的错误情况：

- 未知方法
- 参数格式错误
- `argv` 为空
- `processId` 重复
- 写入未知进程
- 写入非 PTY 进程
- 被沙箱拒绝的文件系统操作

## Rust 接口

该 crate 导出：

- `ExecServerClient`
- `ExecServerError`
- `ExecServerClientConnectOptions`
- `RemoteExecServerConnectArgs`
- 用于进程和文件系统 RPC 的协议请求/响应结构体
- `DEFAULT_LISTEN_URL` 和 `ExecServerListenUrlParseError`
- `ExecServerRuntimeOptions`
- `run_main()`，用于嵌入 websocket 服务器
- `RemoteEnvironmentConfig` 和 `run_remote_environment()`，用于嵌入远程注册模式

调用方必须向 `run_main()` 传入 `ExecServerRuntimeOptions` 和一个显式配置的 `HttpClientFactory`。顶层的 `codex exec-server` 命令根据 `codex` 的 arg0 分派状态和启动标志构建运行时选项，并根据有效的 Codex 配置解析其 HTTP 客户端工厂。`RemoteEnvironmentConfig::new(...)` 还接受远程注册模式应使用的身份验证提供方和 HTTP 客户端工厂；CLI 会在启动远程模式之前，根据 Codex 身份验证状态构建身份验证提供方。

`--proxy-private-ips-via-upstream`（或 `CODEX_EXEC_SERVER_PROXY_PRIVATE_IPS_VIA_UPSTREAM=true`）允许获准的私有 IP 目标使用继承的上游代理。如果没有适用于请求协议的有效代理配置，路由会回退到直接连接。这包括代理设置未设置、格式错误或不受支持的情况。设置 `allow_upstream_proxy=false` 也会使路由保持直连；回环流量始终留在本地。目标策略仍适用于每条路由。要强制所有流量必须经上游路由，需要一个单独的失败即拒绝模式。选定上游代理之后的连接失败会作为错误返回，不会改为直连重试。

<a id="transparent-tcp"></a>

### 透明 TCP

在受管的 `requirements.toml` 中，于你已在使用的网络策略表（`[permissions.network]`、`[network_proxy]` 或 `[experimental_network]`）中设置 `enabled = true` 和 `transparent_tcp = true`。只使用一个表。必须启用受管 SOCKS5。

捕获默认关闭。通过配置请求捕获时，控制器要求使用声明了 `networkProxyTransparentTcp` 的 Linux 执行器。如果沙箱无法打开或配置 `/dev/net/tun`，启动会在命令运行之前失败。要在执行器启动时选择启用：

```sh
codex exec-server --linux-sandbox-transparent-tcp --tcp-upstream-proxy proxy:8088
```

执行器为不透明的 SOCKS 流量选择强制性的明文 HTTP CONNECT 下一跳。HTTP 客户端保留其现有的代理配置。CONNECT 失败后绝不会改为直连重试。上游负责解析主机名；如果禁用了本地绑定，或某条 IP 拒绝/审查规则需要本地解析，则会拒绝具名隧道。私有 IP 字面量还需要 `--proxy-private-ips-via-upstream`；回环地址、链路本地地址和上游自身都会被拒绝。上游必须对其拨号的地址强制执行策略。请参阅 [Linux 宿主要求](../linux-sandbox/README.md#transparent-tcp)。

## 会话示例

初始化：

```json
{"id":1,"method":"initialize","params":{"clientName":"example-client"}}
{"id":1,"result":{"sessionId":"00000000-0000-4000-8000-000000000001","environmentInfo":{"shell":{"name":"bash","path":"/bin/bash"},"cwd":"file:///tmp"}}}
{"method":"initialized","params":{}}
```

启动进程：

```json
{"id":2,"method":"process/start","params":{"processId":"proc-1","argv":["bash","-lc","printf 'ready\\n'; while IFS= read -r line; do printf 'echo:%s\\n' \"$line\"; done"],"cwd":"file:///tmp","env":{"PATH":"/usr/bin:/bin"},"tty":true,"pipeStdin":false,"arg0":null}}
{"id":2,"result":{"processId":"proc-1"}}
{"method":"process/output","params":{"processId":"proc-1","seq":1,"stream":"stdout","chunk":"cmVhZHkK"}}
```

写入进程：

```json
{"id":3,"method":"process/write","params":{"processId":"proc-1","chunk":"aGVsbG8K"}}
{"id":3,"result":{"status":"accepted"}}
{"method":"process/output","params":{"processId":"proc-1","seq":2,"stream":"stdout","chunk":"ZWNobzpoZWxsbwo="}}
```

终止进程：

```json
{"id":4,"method":"process/terminate","params":{"processId":"proc-1"}}
{"id":4,"result":{"running":true}}
{"method":"process/exited","params":{"processId":"proc-1","seq":3,"exitCode":0,"sandboxDenied":false}}
{"method":"process/closed","params":{"processId":"proc-1","seq":4}}
```
