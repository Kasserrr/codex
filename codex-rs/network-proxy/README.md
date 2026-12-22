# codex-network-proxy

`codex-network-proxy` 是 Codex 的本地网络策略强制执行代理。它运行：

- 一个 HTTP 代理（默认 `127.0.0.1:3128`）
- 一个 SOCKS5 代理（默认 `127.0.0.1:8081`，默认启用）

在 Windows 上，托管 HTTP 监听器优先使用端口 `3128-3159`，SOCKS5 监听器优先使用端口 `8081-8112`。显式配置的端口会最先尝试。如果所有首选端口都被占用，代理会保留其现有行为，回退到临时环回端口。

它强制执行允许/拒绝策略，并提供用于只读网络访问的 "limited" 模式。

## 快速开始

### 1) 配置

`codex-network-proxy` 从 Codex 合并后的 `config.toml` 读取配置（通过 `codex-core` 的配置加载）。

网络设置位于所选的权限配置下。配置示例：

```toml
default_permissions = "workspace"

[permissions.workspace.network]
enabled = true
proxy_url = "http://127.0.0.1:3128"
# SOCKS5 listener (enabled by default).
enable_socks5 = true
socks_url = "http://127.0.0.1:8081"
enable_socks5_udp = true
# When `enabled` is false, the proxy no-ops and does not bind listeners.
# When true, respect HTTP(S)_PROXY/ALL_PROXY for upstream requests (HTTP(S) proxies only),
# including CONNECT tunnels in full mode.
allow_upstream_proxy = true
# By default, non-loopback binds are clamped to loopback for safety.
# If you want to expose these listeners beyond localhost, you must opt in explicitly.
dangerously_allow_non_loopback_proxy = false
mode = "full" # default when unset; use "limited" for read-only mode
# HTTPS MITM is enabled automatically when `mode = "limited"` or when MITM hooks are configured.
# The CA private key remains in proxy memory. When MITM is active, spawned commands receive CA
# bundle env vars pointing at immutable public files under $CODEX_HOME/proxy/ so common HTTPS
# clients trust the managed CA.

# If false, local/private networking is rejected. Explicit allowlisting of local IP literals
# (or `localhost`) is required to permit them.
# Hostnames that resolve to local/private IPs are still blocked even if allowlisted.
# Clients that always bypass proxies for loopback, such as Go's `net/http`, remain blocked by
# the operating-system sandbox when local binding is disabled.
# Omitted: true for MXC, false elsewhere. MXC rejects an effective false.
# allow_local_binding = false

# DANGEROUS (macOS-only): bypasses unix socket allowlisting and permits any
# absolute socket path from `x-unix-socket`.
dangerously_allow_all_unix_sockets = false

# Hosts must match the allowlist (unless denied).
# Use exact hosts or scoped wildcards like `*.openai.com` or `**.openai.com`.
# The global `*` wildcard is rejected.
# If no domain entries are marked `allow`, the proxy blocks requests until an allowlist is configured.
[permissions.workspace.network.domains]
"*.openai.com" = "allow"
"localhost" = "allow"
"127.0.0.1" = "allow"
"::1" = "allow"
"evil.example" = "deny"

# MITM hooks match HTTPS requests after CONNECT is terminated.
[permissions.workspace.network.mitm.hooks.github_write]
host = "api.github.com"
methods = ["POST", "PUT"]
path_prefixes = ["/repos/openai/"]
action = ["strip_auth"]

# Named actions can be shared across hooks and overridden by higher-precedence config layers.
[permissions.workspace.network.mitm.actions.strip_auth]
strip_request_headers = ["authorization"]

# macOS-only: allows proxying to a unix socket when request includes `x-unix-socket: /path`.
[permissions.workspace.network.unix_sockets]
"/tmp/example.sock" = "allow"
```

### 2) 运行代理

在 Codex 权限配置中，使用限定作用域的 hook 或凭据替换之前，请在 `[permissions.<profile>.network.mitm]` 上设置 `version = 2`。较旧的客户端会拒绝此表键，因此回滚时不会静默启用无条件的请求头注入。

代理也可以在没有完整 Codex 权限配置的情况下运行。将网络策略放入独立的 JSON 文件：

```json
{
  "network": {
    "enabled": true,
    "proxy_url": "http://127.0.0.1:3128",
    "enable_socks5": false,
    "enable_socks5_udp": false,
    "allow_upstream_proxy": false,
    "allow_local_binding": false,
    "mode": "full",
    "mitm": false,
    "domains": {
      "api.example.com": "allow"
    }
  }
}
```

`mitm` 默认为 `false`。`mitm_ca` 默认为 `None`，未设置时会从序列化的 JSON 中省略。使用 limited 模式或配置了 `mitm_hooks` 时，HTTPS MITM 会自动启用。将 `mitm` 设为 `true` 可显式启用它。代理要求 `network.enabled = true`。未知的策略字段在两种模式下都会被拒绝。独立文档可以包含顶层 `metadata` 值，并可以省略 `constraints`。

```bash
cargo run -p codex-network-proxy -- --config /path/to/network-proxy.json
```

托管宿主必须传入 `--strict`，它会在每个类型化层级拒绝未知字段，并要求显式提供 `constraints` 对象。库调用方可使用 `StaticNetworkProxyConfig::from_slice_strict` 执行相同的检查。

#### 在 Unix 上咨询策略引擎

嵌入式代理可以使用 `NetworkProxyBuilder::policy_decider`。要让独立可执行文件使用单独的策略进程，请运行

```bash
codex-network-proxy --config /path/to/network-proxy.json --strict --policy-socket /run/policy/ask.sock
```

解析后的 JSON 必须将 `constraints.allowlist_expansion_enabled` 显式设为 `true`。切勿为固定的托管允许列表启用扩展。`--strict` 会校验配置。请使用规范路径，指向位于私有目录（0700）中的私有套接字（0600）。代理会检查对端 UID 是否与套接字所有者一致。请将该 UID、配置以及整个路径与工作负载隔离。每个策略上下文都应使用专用套接字。工作负载的 Unix 套接字授权不能与此选项同时使用，因为被允许的路径可能是策略套接字的别名。

显式的域名拒绝优先。静态允许会跳过引擎，因此请省略需要由引擎审查的授权。遇到可审查的未命中时，代理会打开一个 Unix 流并写入一行 JSON，例如 `{"host":"example.org","port":443}`。引擎读取该行，返回 JSON 布尔值 `true` 或 `false`（最多 16 字节），然后关闭流。只有 `true` 表示批准。将 `network.allow_upstream_proxy` 设为 `false`，可在最终拨号时强制执行地址限制。默认情况下，代理可以从环境继承上游代理。在这种情况下，上游可能会再次解析该名称，并选择 Codex 无法检查的 IP。

该答复涵盖当前的 TCP 目标检查。一个 CONNECT 或 SOCKS 隧道可以承载多个请求。UDP 未命中仍会被拒绝。代理不会发送路径、请求头、请求体或命令身份，也绝不会保存域名授权。引擎不可用、答复无效、30 秒超时，或待处理检查超过 32 个时，受影响的请求会被拒绝。没有 `--policy-socket` 时，未命中仍会被拒绝。

#### 审查单个 HTTP 请求

在严格策略套接字命令中添加 `--review-requests --ignore-proxy-env`。只有已解析的 HTTP 请求才能获得批准。单独的 CONNECT 未命中会被拒绝。显式拒绝仍然优先。遇到符合条件的未命中时，代理会在上游 DNS、拨号或凭据替换之前暂停一个请求。静态允许保持其通常行为。必须使用直接传输。不透明隧道、协议升级、trailer、有歧义的路径、不受支持的方法以及超过 16 MiB 的请求体都不能提交升级审查。共享缓冲区预算会限制并发。请求体读取在 30 秒后超时。

该 JSON 行会增加 `protocol` 和 `transaction`，后者包含 `method`、`body_bytes`、`target_sha256`、`headers_sha256` 和 `body_sha256`。这些小写十六进制哈希涵盖带查询的原始路径、已解析的请求头字段以及未经转换的请求体。请求头字段按小写名称排序，值保持接收顺序。每个名称和值前面都加上其字节长度，以大端序 u64 表示。引擎可以识别已知输入，但无法检查其内容。请将哈希视为敏感信息。返回 JSON 字符串 `"allow_once"` 并关闭此流，即可仅批准该请求。布尔值、格式错误的答复、超时或断开连接都会拒绝该请求。

对于 HTTPS 未命中，请启用 `network.mitm`，并提供 `--mitm-ca-certificate` 和 `--mitm-ca-key`。只有公开证书应放入客户端的信任存储。CONNECT 会启动本地 TLS 握手。代理最多允许 32 个待处理的审查握手，每个握手的截止时间为 10 秒。此截止时间不适用于已建立的隧道。每个内部请求都会以 `protocol: "https_connect"` 获得一次新的决策，包括同一隧道上的重复请求。没有拦截时，只能审查明文 HTTP 未命中。

### 在监督进程下运行

对于宿主监督进程，`--http-addr 127.0.0.1:0` 和 `--socks-addr 127.0.0.1:0` 只覆盖本地监听地址；策略文件保持不变。覆盖值必须是环回地址。`--ready-file /run/proxy/generation-ready.json` 会在监听器完成预留并启动后，以原子方式创建一个新的 JSON 文件：`{"http_addr":"127.0.0.1:PORT","socks_addr":null}`（启用 SOCKS 时则为其地址）。每次启动都应在监督进程的私有目录中使用全新路径。工作负载必须无法写入或替换该文件及其任何父目录，否则它可以伪造就绪状态。如果工作负载以同一用户身份运行，仅靠文件权限无法保护该标记。请监控该进程，并在它退出时关闭工作负载路由。

`--ignore-proxy-env` 会禁用由环境选择的上游代理，而不改变解析后的策略，对被拦截的 HTTPS 同样有效。这样，当宿主有自己的路由适配器时可以使用直接传输，并避免因继承的代理变量而意外形成环路。当策略已启用拦截时，`--mitm-ca-certificate PATH --mitm-ca-key PATH` 会选择由宿主拥有的 CA 材料。两个路径都必须提供；请将私钥保存在工作负载之外。这些运行时选项不会放宽域名或方法权限。

### 3) 让客户端指向代理

对于 HTTP(S) 流量：

```bash
export HTTP_PROXY="http://127.0.0.1:3128"
export HTTPS_PROXY="http://127.0.0.1:3128"
export WS_PROXY="http://127.0.0.1:3128"
export WSS_PROXY="http://127.0.0.1:3128"
```

对于 SOCKS5 流量（当 `enable_socks5 = true` 时）：

```bash
export ALL_PROXY="socks5h://127.0.0.1:8081"
```

### 4) 理解阻止行为 / 调试

请求被阻止时，代理会返回 `403`，并包含：

- `x-proxy-error`：以下值之一：
  - `blocked-by-allowlist`
  - `blocked-by-denylist`
  - `blocked-by-method-policy`
  - `blocked-by-policy`

在 "limited" 模式下，只允许 `GET`、`HEAD` 和 `OPTIONS`。HTTPS `CONNECT` 请求和 `:443` 上的 HTTPS SOCKS5 TCP 目标需要 MITM 才能强制执行 limited 模式的方法策略；否则会被阻止。SOCKS5 UDP 和非 HTTPS 的 SOCKS5 TCP 在 limited 模式下仍会被阻止。

WebSocket 客户端通常通过 HTTPS `CONNECT` 为 `wss://` 建立隧道；这些 CONNECT 目标仍会经过相同的主机允许列表/拒绝列表检查。

### 上游请求的工具调用归属

托管执行器可以将 `CODEX_TOOL_CALL_ATTRIBUTION_PROXY` 设为某个上游代理的 HTTP(S) URL，该代理会使用并剥离 `x-openai-internal-tool-call-id`。选中该端点时，执行作用域的代理会将控制器的工具调用 ID 附加到明文 HTTP 请求或外层 HTTPS CONNECT。请在执行器的进程环境中设置此选项。不设置则禁用归属。直连目标和其他上游代理不会收到归属请求头。

## 库 API

`codex-network-proxy` 可以作为库嵌入，其 API 很精简：

```rust
use codex_network_proxy::{NetworkProxy, NetworkDecision, NetworkPolicyRequest};

let proxy = NetworkProxy::builder()
    .http_addr("127.0.0.1:8080".parse()?)
    .policy_decider(|request: NetworkPolicyRequest| async move {
        // Example: auto-allow when exec policy already approved a command prefix.
        if let Some(command) = request.command.as_deref() {
            if command.starts_with("curl ") {
                return NetworkDecision::Allow;
            }
        }
        NetworkDecision::Deny {
            reason: "policy_denied".to_string(),
        }
    })
    .build()
    .await?;

let handle = proxy.run().await?;
handle.shutdown().await?;
```

启用 unix 套接字代理时（`unix_sockets` 或 `dangerously_allow_all_unix_sockets`），代理绑定覆盖仍会限制为环回地址，以避免代理变成通往本地守护进程的远程桥接。

### 策略 hook（exec-policy 映射）

代理公开了一个策略 hook（`NetworkPolicyDecider`），可以覆盖仅由允许列表导致的阻止。当嵌入应用提供 `command` 和 `exec_policy_hint` 字段时，它会收到这些字段。这使 core 能够将 exec 审批映射到网络访问，例如，如果用户已在某个会话中批准 `curl *`，决策器就可以自动允许源自该命令的网络请求。

**重要：** 显式拒绝规则仍然优先。决策器只有机会覆盖 `not_allowed`（允许列表未命中），不能覆盖 `denied` 或 `not_allowed_local`。

## OTEL 审计事件（嵌入式/托管）

当 `codex-network-proxy` 嵌入托管 Codex 运行时时，策略决策会发出结构化的 OTEL 兼容事件，其中 `target=codex_otel.network_proxy`。

事件名称：

- `codex.network_proxy.policy_decision`
  - 针对每个策略决策发出（`domain` 和 `non_domain`）。
  - `network.policy.scope = "domain"` 用于主机策略评估（`evaluate_host_policy`）。
  - `network.policy.scope = "non_domain"` 用于模式守卫/代理状态检查（包括 unix 套接字守卫路径和 unix 套接字允许决策）。

通用字段：

- `event.name`
- `event.timestamp`（RFC3339 UTC，毫秒精度）
- 可选元数据：
  - `conversation.id`
  - `app.version`
  - `user.account_id`
- 策略/网络：
  - `network.policy.scope`（`domain` 或 `non_domain`）
  - `network.policy.decision`（`allow`、`deny` 或 `ask`）
  - `network.policy.source`（`baseline_policy`、`mode_guard`、`proxy_state`、`decider`）
  - `network.policy.reason`
  - `network.transport.protocol`
  - `server.address`
  - `server.port`
  - `http.request.method`（缺失时默认为 `"none"`）
  - `client.address`（缺失时默认为 `"unknown"`）
  - `network.policy.override`（仅当决策器的允许覆盖基线 `not_allowed` 时为 `true`）

Unix 套接字阻止路径的审计使用哨兵端点值：

- `server.address = "unix-socket"`
- `server.port = 0`

审计事件刻意避免记录完整的 URL/路径/查询数据。

## 平台说明

- 通过 `x-unix-socket` 请求头进行 Unix 套接字代理**仅限 macOS**；其他平台会拒绝 unix 套接字请求。
- HTTPS 隧道通过 Rama 的 `rama-tls-rustls` 使用 rustls；这可以避免在混合 TLS 依赖图中出现 BoringSSL/OpenSSL 符号冲突。

## 安全说明（重要）

本节说明 `codex-network-proxy` 实现的保护措施，以及它能合理保证的边界。

- 允许列表优先策略：如果 `domains` 没有 `allow` 条目，在配置允许列表之前，请求都会被阻止。
- 域名模式：支持精确主机，`*.example.com` 仅匹配子域名，`**.example.com` 匹配顶点域名及其子域名；全局 `*` 通配符仅在为允许列表编译显式启用时才被接受，否则会被拒绝。
- 在域名模式中，`?` 恰好匹配一个字节，包括点号。例如，`api?.example.com` 匹配 `api1.example.com`，但不匹配 `api.example.com` 或 `api12.example.com`。它可以在允许和拒绝条目中与 `*`、`*.` 和 `**.` 组合使用。匹配使用 UTF-8 字节，ASCII 不区分大小写；不会在 Unicode 域名与 IDNA/Punycode 之间转换。以 Punycode 形式到达的国际化域名必须使用其 Punycode 拼写进行匹配。
- 拒绝优先：标记为 `deny` 的 `domains` 条目始终覆盖允许列表。
- 本地/私有网络保护：当 `allow_local_binding = false` 时，代理会阻止环回地址以及常见的私有/链路本地地址段。必须将本地 IP 字面量（或 `localhost`）显式加入允许列表才能放行；解析到本地/私有 IP 的主机名即使在允许列表中也仍会被阻止（尽力而为的 DNS 查询）。
- Limited 模式强制执行：
  - 只允许 `GET`、`HEAD` 和 `OPTIONS`
  - HTTPS `CONNECT` 请求和 `:443` 上的 HTTPS SOCKS5 TCP 目标需要 MITM，以便代理强制执行 limited 模式的方法策略；SOCKS5 UDP 和非 HTTPS 的 SOCKS5 TCP 仍会被阻止
- 监听器安全默认值：
  - 除非通过 `dangerously_allow_non_loopback_proxy` 显式启用，否则 HTTP 代理监听器会将非环回绑定限制为环回地址
- 启用 unix 套接字代理时，所有代理监听器都会强制使用环回地址，以避免代理变成通往本地守护进程的远程桥接。
- `dangerously_allow_all_unix_sockets = true` 会完全绕过 unix 套接字允许列表（仍仅限 macOS 且仅限绝对路径）。仅在严格受控的环境中使用。
- `enabled` 在运行时强制执行；为 false 时，代理不执行任何操作，也不绑定监听器。
  限制：

- 如果不将解析出的 IP 一直固定到传输层，就很难完全防止 DNS 重绑定。如果你的威胁模型包括恶意 DNS，请同时在更低层强制执行网络出口控制（例如防火墙 / VPC / 企业代理策略）。

### 原生 AWS 签名和精确机密替换

可信的 `aws_sigv4` 操作会将 `placeholder_access_key_id` 与真实的 `access_key_id`、`secret_access_key` 以及可选的 `session_token` 配对。后三者引用代理进程中的文件或环境变量。它们在启动时解析；要轮换它们，请替换代理安装实例。

对于本地 Codex，请在 `config.toml` 的 `[features]` 下启用 `credential_masking = true`，并在代理操作上设置 `placeholder_access_key_id = "CODEXMASKEDWORKSPACE"`。本地托管命令会在其标准 AWS 环境中收到虚拟的访问密钥和机密，对于临时凭据还会收到虚拟的会话令牌。AWS 环境为空时，会选择唯一配置的凭据对。有多个凭据对时，请将 `AWS_ACCESS_KEY_ID` 设为目标占位符。无关的访问密钥或显式的 `AWS_PROFILE` 会保持自身的选择。已配置凭据的继承副本会在子进程环境值和受保护的 shell 快照中被掩码。基于文件的凭据需要设置能阻止子进程访问的文件系统权限。AWS CLI 或 SDK 使用虚拟机密签名。在精确匹配主机、方法和路径的 hook 授权该请求后，代理会识别 SigV4 凭据范围中的占位符，并针对已配置的 HTTPS 端口（默认 443）、区域和服务重新签名。虚拟 ID 用于选择凭据对，并且对工作负载可见。未签名的请求和使用其他凭据的请求遵循普通的网络和 hook 策略，并保留其原始 AWS 身份。占位符匹配但范围无效或签名不受支持的请求会被拒绝。

重新签名会保留客户端时间戳和已签名的请求头，并在配置了真实会话令牌时替换为该令牌。AWS SDK 会在请求头变更之后对转发的字节签名。字面载荷使用 30 秒的截止时间和默认 8 MiB 的缓冲区限制（最大 16 MiB）。显式的 `UNSIGNED-PAYLOAD` 以流式传输，不使用签名缓冲区。OpenSearch Serverless 要求使用字面载荷哈希。经过掩码的预签名 URL、SigV4a、AWS 签名流以及声明的 trailer 会被拒绝。

注入的请求头还可以设置 `placeholder`，要求在替换机密之前，整个请求头值与某一个值精确匹配。值缺失、不匹配或重复时，会失败即拒绝。此形式要求使用 HTTPS 端口 443，且不能修改路由或分帧请求头。解析后的机密请求头和签名请求头在诊断信息中会标记为敏感。请求体替换以 `body_secret_substitution` 的形式提供，包含 `replacements`（每项包含一个精确的 `placeholder` 和一个可信的 `secret` 来源）、`port` 和 `max_body_bytes`。标记必须是 16–256 字节的不透明 ASCII 值。输入和展开后的输出均有上限（默认 8 MiB，最大 16 MiB），每个解析后的凭据上限为 64 KiB，最多可替换 65,536 处。搜索工作量的上限为最坏情况下 256 MiB 的字节比较；请求可能在达到请求体大小限制之前就超出此上限。压缩载荷、trailer、随请求提供的载荷完整性请求头以及 AWS 流式签名都会失败即拒绝。支持跨 HTTP 请求体分块的标记；重叠的绑定或出现位置会被拒绝。替换精确到字节，不执行 JSON/表单转义，也不进行正则表达式解释。调用方必须选择适合载荷编码的标记。内容长度会重新计算，SigV4 在替换之后运行，因此它对实际传输的请求体计算哈希。每个请求最多可以匹配一个签名操作和一个请求体替换操作；请将请求体绑定合并到一个操作中，以避免转换顺序产生歧义。

所有原生缓冲阶段共享八个请求槽位，等待时间上限为五秒。每个租约都跟随已准备好的请求体，直到请求体被消费或丢弃；即使上游连接缓慢，16 MiB 的请求体上限也会限制所保留的内存。

### Linux 上的控制器生命周期

使用 `--strict --policy-socket PATH --policy-session` 时，请省略 `--config`。第一个流会收到一个四字节大端序长度，以及最多 1 MiB 的 JSON `[strict_policy_json_string, managed_review_domains]`。托管审查选择器单独传递，因为普通 JSON 不能授予或覆盖它们。控制器会保持该流打开。代理在启动期间和处理请求时都会监视它。EOF、读取错误或意外数据会取消启动，或停止正在运行的代理及其隧道。没有心跳机制。如果控制器挂起，或另一个进程在控制器崩溃后仍保持其一端打开，静态允许的流量可以继续。

代理可能在就绪文件写入停滞期间退出。每次启动都应使用全新的私有目录，并在进程退出后清理所有残留文件。后续连接必须来自相同的控制器 PID，并在询问中增加 `protocol`（`http`、`https_connect` 或 `socks5_tcp`）。每个会话都应使用新的套接字和进程。服务器在发送策略或处理任何询问之前，必须对预期的子进程进行身份验证。
