# codex-http-client

`codex-http-client` 是各 Codex crate 共用的底层 HTTP 传输层。它被设计为工作区中直接集成 `reqwest` 的唯一归属；产品 crate 应使用本 crate 中的类型，而不是自行构造 `reqwest::Client` 值。

集中构造客户端可以让出站请求遵循相同的策略，并避免创建会使 reqwest 连接池碎片化的短生命周期客户端。具体来说，本 crate 负责：

- 用于出站 HTTP 调用的请求、响应、流式传输和传输层类型；
- 通过 `CODEX_CA_CERTIFICATE` 和 `SSL_CERT_FILE` 处理自定义 CA；
- 显式的出站代理策略，包括系统、PAC/WPAD、环境变量和直连路由；
- 感知路由的客户端池化和重定向处理；
- 追踪头注入和可选的请求诊断；以及
- 需主动启用的 ChatGPT Cloudflare cookie 存储。

另一个重要动机是对 `respect_system_proxy` 特性提供一致的支持。该特性需要的不只是启用 reqwest 的默认代理行为：Codex 必须针对每个目标解析平台系统设置和 PAC/WPAD，在不混用路由的前提下池化连接，并独立解析重定向目标。

更高层的重试、SSE 和请求尝试遥测策略仍位于 `codex-client` 中。

## 出站代理策略

根据生效的应用配置构造一个 `HttpClientFactory`，并将其传给发起请求的组件。调用点不应自行检查特性开关，也不应自行选择 `OutboundProxyPolicy::ReqwestDefault`。

该工厂的策略有两种模式：

- `RespectSystemProxy` 针对完整的请求 URL 解析路由。首先考虑平台系统设置和 PAC/WPAD，其次是显式的代理环境变量，最后是直连。
- `ReqwestDefault` 保留传输层的旧版代理行为。它是为禁用系统代理支持的配置而存在的，并不是供新调用点图方便使用的默认值。

之所以存在这两种模式，是因为 `respect_system_proxy` 目前是可配置的。如果它将来成为不可配置的内置行为，应用层的特性解析、策略选择以及大部分有条件的 `ReqwestDefault` 接线代码都可以移除。感知路由的实现仍然需要保留：系统和 PAC 的决策可能因完整 URL 而异，重定向可能选择不同的路由，而例外的直连路由需求必须保持显式且可审计。

如果客户端只与一个已知目标通信，请构建一次并持续持有：

```rust
use codex_http_client::ClientRouteClass;

let client = http_client_factory.build_client(api_url, ClientRouteClass::Api)?;
let response = client.get(api_url).send().await?;
```

当客户端需要额外的共享配置时，使用 `HttpClientBuilder`：

```rust
use codex_http_client::ClientRouteClass;
use codex_http_client::HttpClientBuilder;

let client = HttpClientBuilder::new()
    .default_headers(default_headers)
    .build_respecting_outbound_proxy_policy(
        &http_client_factory,
        api_url,
        ClientRouteClass::Api,
    )?;
```

终结方法刻意设计得很明确。产品流量通常应使用 `build_respecting_outbound_proxy_policy`。`build_direct` 仅限例外情况使用，应保留给有文档说明的需求，例如封闭的本地测试夹具、localhost 回调，或出口路由另行处理的沙箱流量。使用传输层默认值和自定义 CA 回退的终结方法是已弃用的旧版兼容路径，不得用于新的产品流量。

## 感知路由的池化

当组件可能向多个 URL 发送请求或需要跟随重定向时，使用长生命周期的 `RouteAwareClientPool`：

```rust
use codex_http_client::ClientRouteClass;
use codex_http_client::RouteAwareClientPool;

let client_pool =
    RouteAwareClientPool::new(http_client_factory.clone(), ClientRouteClass::Api);
let response = client_pool.get(request_url).send().await?;
```

使用 `RespectSystemProxy` 时，代理选择可能取决于完整 URL，而不仅仅是其源（origin）。因此，该池会解析每个请求 URL，并按解析出的路由缓存最多 16 个传输客户端。这样既能复用连接，又不会意外地通过固定到错误路由的客户端发送某个 URL。

重定向也需要同样处理。Reqwest 通常在一次客户端执行内部跟随重定向，这会跳过 Codex 针对重定向目标的路由选择。在 `RespectSystemProxy` 模式下，该池会自行跟随重定向、解析每一跳，并在源发生变化时移除敏感请求头。

不要为每个请求都新建 `HttpClient`、`HttpClientFactory` 或 `RouteAwareClientPool`。请将客户端或池存放在拥有该流量的组件上，以便复用其连接。

## 敏感请求数据

普通客户端会输出包含请求 URL 和响应头的调试诊断信息。对于这些值可能包含凭据的端点，请使用 `HttpClientFactory::build_client_without_request_logging` 或 `RouteAwareClientPool::new_without_request_logging`。对应的 ChatGPT cookie 池构造函数是 `with_chatgpt_cloudflare_cookies_without_request_logging`。

包装类型的 `Debug` 实现会对请求 URL 和解析后的代理设置进行脱敏，但调用方仍应尽可能避免在 URL 中放入机密信息。

## 适配更高层客户端

使用传输抽象的代码应转换已配置的包装类型，而不是构造原始的 reqwest 客户端：

```rust
use codex_http_client::ClientRouteClass;
use codex_http_client::ReqwestTransport;

let client = http_client_factory.build_client(api_url, ClientRouteClass::Api)?;
let transport = ReqwestTransport::from_http_client(client);
```

如果现有的包装接口无法支持某个用例，请扩展 `codex-http-client`，而不是在另一个第一方 crate 中添加对 `reqwest` 的直接依赖。
