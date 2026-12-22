# codex-responses-api-proxy

#### 太长不看：

```
# Launch the proxy, dump request/response pairs to /tmp/proxy
cd path/to/codex/codex-rs
cargo build
echo $OPENAI_API_KEY | ./target/debug/codex-responses-api-proxy \
    --port 60001 \
    --dump-dir /tmp/proxy


# Add this to ~/.codex/config.toml:

[model_providers.codex-responses-api-proxy]
name = 'codex-responses-api-proxy'
base_url = 'http://127.0.0.1:60001/v1'
wire_api='responses'

[profiles.proxy]
model_provider = "codex-responses-api-proxy"


# Use it
codex -p proxy
```

# 详细文档

一个严格的 HTTP 代理，将 `POST /v1/responses` 转发到 OpenAI API（`https://api.openai.com`）。它默认使用 API 密钥进行身份验证，也可以使用通过 GitHub Actions OIDC 获取的短期 OpenAI 凭据。除下文所述的可选关闭端点外，其他请求都会以 `403 Forbidden` 拒绝。

## 使用 API 密钥（默认）

**重要**：`codex-responses-api-proxy` 设计为由有权访问 `OPENAI_API_KEY` 的特权用户运行，这样非特权用户就无法检查或篡改该进程。不过，如果指定了 `--http-shutdown`，非特权用户**可以**向 `/shutdown` 发出 `GET` 请求来关闭服务器，因为非特权用户无法发送 `SIGTERM` 来终止该进程。

有权访问 `OPENAI_API_KEY` 的特权用户（即 `root` 或拥有 `sudo` 权限的用户）可运行以下命令启动服务器，因为 `codex-responses-api-proxy` 从 `stdin` 读取身份验证令牌：

```shell
printenv OPENAI_API_KEY | env -u OPENAI_API_KEY codex-responses-api-proxy --http-shutdown --server-info /tmp/server-info.json
```

随后，非特权用户按如下方式运行 Codex，并动态指定 `model_provider`：

```shell
PROXY_PORT=$(jq .port /tmp/server-info.json)
PROXY_BASE_URL="http://127.0.0.1:${PROXY_PORT}"
codex exec -c "model_providers.openai-proxy={ name = 'OpenAI Proxy', base_url = '${PROXY_BASE_URL}/v1', wire_api='responses' }" \
    -c model_provider="openai-proxy" \
    'Your prompt here'
```

非特权用户使用完毕后，可以用 `curl` 关闭服务器（因为无法使用 `kill -SIGTERM`）：

```shell
curl --fail --silent --show-error "${PROXY_BASE_URL}/shutdown"
```

## GitHub Actions OIDC（OpenAI API）

该代理可以将 GitHub Actions OIDC 身份交换为短期的 OpenAI API 服务账号凭据。这样就无需在 GitHub secrets 中存储长期有效的 OpenAI API 密钥。它要求工作流/作业具有 `permissions: { id-token: write, contents: read }`，并需要 OpenAI 组织所有者配置工作负载身份提供方和服务账号映射。请参阅 [OpenAI GitHub Actions 联合身份指南](https://developers.openai.com/api/docs/guides/workload-identity-federation/github-actions)。请将提供方的 audience 设置为工作流所用的确切值，并将映射限制为受信任的仓库、ref 和工作流声明。

在此模式下，stdin 提供的是 GitHub 的 `ACTIONS_ID_TOKEN_REQUEST_TOKEN`，**而不是**签发的 GitHub OIDC JWT 或 OpenAI API 密钥。代理需要该请求凭据，以便在长时间运行期间请求新的主体令牌。

对于通过 npm 安装的代理，下面的示例请使用 Node.js 24 或更高版本。它设置了 `NODE_OPTIONS=--disable-sigusr1`，以保护启动器的凭据输入不被 Node 调试器读取。npm 包接受的某些较旧 Node 版本不支持此选项，会在启动代理之前退出。若要在没有 Node.js 的情况下运行，请将示例中的 `codex-responses-api-proxy` 替换为原生二进制文件的路径；管道和环境处理方式保持不变。

请以 GitHub Actions 变量的形式提供 audience、提供方 ID 和服务账号 ID（它们不是机密）。与 API 密钥示例一样，以特权用户身份启动代理：

```bash
printenv ACTIONS_ID_TOKEN_REQUEST_TOKEN | (
  exec env -u ACTIONS_ID_TOKEN_REQUEST_TOKEN -u NODE_OPTIONS \
    NODE_OPTIONS=--disable-sigusr1 \
    codex-responses-api-proxy \
    --github-oidc \
    --oidc-audience "$OPENAI_WIF_AUDIENCE" \
    --identity-provider-id "$OPENAI_IDENTITY_PROVIDER_ID" \
    --service-account-id "$OPENAI_SERVICE_ACCOUNT_ID" \
    --github-oidc-request-url "$ACTIONS_ID_TOKEN_REQUEST_URL" \
    --http-shutdown --server-info /tmp/server-info.json
)
```

使用 `--github-oidc` 时，四项 OIDC 设置均为必需；未使用它时，这些设置会被拒绝。请如上所示，直接传入由受信任的 GitHub runner 提供的 `ACTIONS_ID_TOKEN_REQUEST_URL` 作为 `--github-oidc-request-url`。不要用工作流输入、仓库内容或不受信任的子进程来设置或覆盖它。代理会将 GitHub 请求凭据发送到该 URL。它要求使用 HTTPS 并拒绝重定向，但不会验证目标是否归 GitHub 所有。不要用 OIDC issuer 或 discovery URL 代替。

在 OIDC 模式下，只允许默认的 `https://api.openai.com/v1/responses` 上游，并且令牌请求和 Responses 请求的重定向均被禁用。Azure/自定义提供方 URL 在 API 密钥模式下仍可使用。

无论使用哪种凭据，都请像上面的示例那样使用真正的管道。Bash 的 here-string 和 here-document 可能会创建包含凭据的可定位（seekable）临时文件。如果要在后台运行代理，不要把整个管道包装在另一个 shell 中：该 shell 在等待期间可能会保留原始凭据环境。

代理会在写入服务器信息之前执行一次初始交换。它将访问令牌保存在进程内存中，在到期前使用新的 GitHub JWT 进行续期，并将并发续期串行化。续期失败时采取失败即拒绝策略，返回 HTTP 502；它不会重用已过期的令牌，也不会重放 Responses POST。它会将该失败结果共享给等待中的请求，并将后续交换尝试推迟一秒，此后每次失败延迟加倍，最长 30 秒。交换成功后会重置该延迟。如果 Responses 端点返回 401，代理会透传该响应，并且只丢弃该次请求所用的凭据；下一个请求可以获取新的凭据。

代理绝不会通过其本地 HTTP API 返回令牌。诊断信息中会隐去令牌端点的错误正文以及携带凭据的 URL 错误。

**调用方职责**：使用现有的特权进程保护措施运行代理。在启动 Codex 或任何不受信任的子进程**之前**，从环境中移除 `ACTIONS_ID_TOKEN_REQUEST_TOKEN` 和 `ACTIONS_ID_TOKEN_REQUEST_URL`。代理无法为其他步骤清理父级 GitHub runner 的环境。绝不要将 GitHub 或 OpenAI bearer 令牌放入参数、Codex 配置、server-info 文件、`GITHUB_OUTPUT` 或 `GITHUB_ENV`。请保持与 API 密钥模式相同的权限分离。OIDC 模式使用敏感 HTTP 标头，并对临时凭据缓冲区清零；对于经过 HTTP/JSON 客户端的令牌，它不提供 API 密钥路径所具有的单一静态、已 mlock 内存分配保证。

## 行为

- 默认从 `stdin` 读取 API 密钥。使用 `--github-oidc` 时，则读取 GitHub OIDC 请求凭据；见上文。
- 在 API 密钥模式下，将标头值格式化为 `Bearer <key>`，并尝试对保存该标头的内存执行 `mlock(2)`，使其不会被交换到磁盘。
- 在提供的端口上监听；如果未指定 `--port`，则使用临时端口。
- 只接受 `POST /v1/responses`（不带查询字符串）。请求正文会转发到配置的上游（默认为 `https://api.openai.com/v1/responses`），并将 `Authorization` 设置为所选的 API 密钥或 OpenAI 访问令牌。所有原始请求标头（传入的 `Authorization` 除外）都会转发到上游，其中 `Host` 会被覆盖为上游主机。对于其他请求，除可选的关闭端点外，均响应 `403`。
- 可选择写入一个包含服务器信息的单行 JSON 文件，目前为 `{ "port": <u16>, "pid": <u32> }`。
- 可选择将请求/响应的 JSON 转储写入某个目录。每个被接受的请求都会得到一对共享序号/时间戳前缀的文件，例如 `000001-1846179912345-request.json` 和 `000001-1846179912345-response.json`。标头值会完整转储，但 `Authorization` 以及名称中包含 `cookie` 的任何标头会被脱敏。正文会尽可能写为解析后的 JSON，否则写为 UTF-8 文本。
- 可选的 `--http-shutdown` 会启用 `GET /shutdown`，以退出码 `0` 终止进程。这样，一个用户（例如 `root`）可以启动代理，而宿主机上的另一个非特权用户可以将其关闭。

## CLI

```
codex-responses-api-proxy [--port <PORT>] [--server-info <FILE>] [--http-shutdown] [--upstream-url <URL>] [--dump-dir <DIR>]
  [--github-oidc --oidc-audience <AUDIENCE> --identity-provider-id <ID>
   --service-account-id <ID> --github-oidc-request-url <URL>]
```

- `--port <PORT>`：在 `127.0.0.1` 上绑定的端口。如果省略，则选择一个临时端口。
- `--server-info <FILE>`：如果设置，代理开始监听后会写入一行 JSON，内容为 `{ "port": <PORT>, "pid": <PID> }`。
- `--http-shutdown`：如果设置，则启用 `GET /shutdown`，以退出码 `0` 退出进程。
- `--upstream-url <URL>`：请求转发目标的绝对 URL。默认为 `https://api.openai.com/v1/responses`。
- `--dump-dir <DIR>`：如果设置，则在此目录下为每次被接受的代理调用写入一个请求 JSON 文件和一个响应 JSON 文件。文件名使用共享的序号/时间戳前缀，便于将每对文件对应起来。
- 身份验证在 API 密钥模式下为 `Authorization: Bearer <key>`，在 OIDC 模式下为 `Authorization: Bearer <OpenAI access token>`。

以 Azure 为例（请确保你的部署接受 `Authorization: Bearer <key>`）：

```shell
printenv AZURE_OPENAI_API_KEY | env -u AZURE_OPENAI_API_KEY codex-responses-api-proxy \
  --http-shutdown \
  --server-info /tmp/server-info.json \
  --upstream-url "https://YOUR_PROJECT_NAME.openai.azure.com/openai/deployments/YOUR_DEPLOYMENT/responses?api-version=2025-04-01-preview"
```

## 说明

- 只允许 `POST /v1/responses`。不允许任何查询字符串。
- 所有请求标头都会转发到上游调用（`Authorization` 和 `Host` 会被覆盖，除此之外不变）。响应状态和 content-type 与上游保持一致。

## 加固细节

我们谨慎地限制对内存中所保留的 `OPENAI_API_KEY` 值的访问/复制：

- 我们利用 [`codex_process_hardening`](https://github.com/openai/codex/blob/main/codex-rs/process-hardening/README.md)，使 `codex-responses-api-proxy` 在标准进程加固技术的保护下运行。
- 启动时，我们在栈上分配一个 `1024` 字节的缓冲区，并将 `"Bearer "` 复制到缓冲区开头。
- 然后从 `stdin` 读取，将内容复制到缓冲区中 `"Bearer "` 之后的位置。
- 在验证密钥匹配 `/^[a-zA-Z0-9_-]+$/`（且未超出缓冲区）后，我们从该缓冲区创建一个 `String`（因此数据此时位于堆上）。
- 我们使用 https://crates.io/crates/zeroize 将栈上分配的缓冲区清零，使该操作不会被编译器优化掉。
- 我们对该 `String` 调用 `.leak()`，以便将其内容视为 `&'static str`，因为它将在进程的剩余生命周期内一直存在。
- 在 UNIX 上，我们对支撑该 `&'static str` 的内存执行 `mlock(2)`。
- 在构建 HTTP 请求时使用该 `&'static str`，我们通过 `HeaderValue::from_static()` 避免复制 `&str`。
- 我们还对 `HeaderValue` 调用 `.set_sensitive(true)`，理论上这会向 HTTP 栈的其他部分表明，应对该标头给予“特别关照”以避免泄漏：

https://github.com/hyperium/http/blob/439d1c50d71e3be3204b6c4a1bf2255ed78e1f93/src/header/value.rs#L346-L376
