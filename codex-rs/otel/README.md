# codex-otel

`codex-otel` 是 Codex 的 OpenTelemetry 集成 crate。它提供：

- 日志/追踪/指标导出器的提供方装配（`codex_otel::OtelProvider` 和 `codex_otel::provider`）。
- 通过 `codex_otel::SessionTelemetry` 发出会话范围的业务事件。
- 通过 `codex_otel::metrics` 提供底层指标 API。
- 通过 `codex_otel::trace_context` 和 crate 根的重新导出提供追踪上下文辅助函数。

## 将遥测数据发送到托管网关

在已有托管 `[gateway]` 注册并采用 OAuth 标头传递的情况下，可在 OTEL 配置中为每种信号独立选择该网关。

```toml
[otel]
exporter = "gateway"
metrics_exporter = "gateway"
trace_exporter = "gateway"
```

Codex 会将二进制 OTLP/HTTP 发送到已注册 Gateway URL 下的 `/v1/logs`、`/v1/metrics` 和 `/v1/traces`。即使推理由其他提供方处理，它也会使用已保存的 Gateway OAuth 会话。默认值为 `Authorization: Bearer`。如果你的 Gateway 使用自定义标头，请在托管的 `requirements.toml` 中为推理和遥测设置相同的标头。

```toml
[gateway.auth.delivery]
kind = "header"
name = "X-Gateway-Authorization"
```

Codex 在遥测请求中只发送 Gateway 凭据。Bundle 拉取仍使用 `Authorization: Bearer`。该导出器要求采用标头传递。

托管 OAuth 发现尚未完成时，该信号会保持关闭，直到解析后的配置加载完成。请按正常方式登录网关。后台导出绝不会打开浏览器，并且需要可用的登录状态。收到 401 时，允许刷新一次凭据并重放一次原始批次。重定向已禁用。

如需使用单独的收集器，请使用常规的 `otlp-http` 导出器。它绝不会收到网关登录信息。headers helper 和网关 OAuth 不能为同一个导出器提供凭据。现有的提示词和响应日志偏好设置仍然适用。

## 追踪与日志

从 `OtelSettings` 创建 OTEL 提供方。该提供方还会配置指标（启用时）。随后，请将其各层附加到你的 `tracing_subscriber` registry：

```rust
use codex_http_client::{HttpClientFactory, OutboundProxyPolicy};
use codex_otel::OtelExporter;
use codex_otel::OtelHttpProtocol;
use codex_otel::OtelSettings;
use codex_otel::OtelProvider;
use tracing_subscriber::prelude::*;

let settings = OtelSettings {
    headers_helper: None,
    http_client_factory: HttpClientFactory::new(OutboundProxyPolicy::ReqwestDefault),
    environment: "dev".to_string(),
    service_name: "codex-cli".to_string(),
    service_version: env!("CARGO_PKG_VERSION").to_string(),
    exporter: OtelExporter::OtlpHttp {
        auth: None,
        endpoint: "https://otlp.example.com".to_string(),
        headers: std::collections::HashMap::new(),
        protocol: OtelHttpProtocol::Binary,
        tls: None,
    },
    trace_exporter: OtelExporter::OtlpHttp {
        auth: None,
        endpoint: "https://otlp.example.com".to_string(),
        headers: std::collections::HashMap::new(),
        protocol: OtelHttpProtocol::Binary,
        tls: None,
    },
    metrics_exporter: OtelExporter::None,
    runtime_metrics: false,
    span_attributes: std::collections::HashMap::new(),
    resource_attributes: std::collections::HashMap::new(),
    tracestate: std::collections::BTreeMap::new(),
};

if let Some(provider) = OtelProvider::try_new(&settings)? {
    let registry = tracing_subscriber::registry()
        .with(provider.logger_layer())
        .with(provider.tracing_layer());
    registry.init();
}
```

### 自定义资源属性

使用一个字符串到字符串的映射，为显式配置的 OTLP 日志、追踪和指标目标（HTTP 或 gRPC）附加资源元数据：

```toml
[otel.resource_attributes]
"deployment.team.name" = "platform"
"deployment.environment.name" = "production"
```

这些值出现在 OTLP 的 `ResourceLogs`、`ResourceSpans` 和 `ResourceMetrics` 上，而不是出现在单条记录、span 或指标数据点上。它们不会发送到 Codex 内置的分析导出器。配置资源元数据不会启用任何导出器，也不会改变分析数据收集的同意状态。

SDK 资源检测会保留。优先级从高到低依次为：Codex 自有的内置属性、配置的资源属性、SDK 检测到的属性（包括 `OTEL_RESOURCE_ATTRIBUTES`）。`service.name`、`service.version`、`env` 和 `host.name` 为保留属性，即使某些信号不会发出其中全部属性也是如此。指标还会保留其检测到的 `os` 和 `os_version` 值。省略该映射时，现有资源保持不变。现有的环境变量处理方式得以保留，但配置此映射不需要任何环境变量或中间收集器。

空属性键会被忽略，并产生启动警告；其他有效条目会保留。值必须是字符串。托管要求可以在同一映射中设置单个键：优先级更高的托管值生效，而不相关的用户键仍可编辑。内置属性的优先级同样适用于托管元数据。请将这些值视为会被导出的元数据，不要在其中放入凭据。

配置的 span 属性和 W3C tracestate 成员字段会应用到导出的追踪 span 以及传播的追踪上下文：

```toml
[otel.span_attributes]
"example.trace_attr" = "enabled"

[otel.tracestate.example]
alpha = "one"
beta = "two"
```

配置的 tracestate 成员和编码后的值必须是有效的 W3C tracestate。每个嵌套表都会在该成员内编码为以分号分隔的 `key:value` 字段。如果传播的追踪上下文已包含该具名成员，Codex 会对配置的字段执行更新或插入，并保留该成员中的其他字段。此配置形式不支持设置不透明的 tracestate 成员值。无效的追踪元数据条目会在配置加载时被忽略，并作为启动警告报告。

## SessionTelemetry（事件）

`SessionTelemetry` 为追踪事件添加一致的元数据，并帮助记录 Codex 特有的会话事件。丰富的会话/业务事件应通过 `SessionTelemetry` 发出；由子系统负责的审计事件可以留在所属子系统中。

```rust
use codex_otel::SessionTelemetry;

let manager = SessionTelemetry::new(
    conversation_id,
    model,
    slug,
    account_id,
    account_email,
    auth_mode,
    originator,
    log_user_prompts,
    terminal_type,
    session_source,
);

manager.user_prompt(&prompt_items);
```

### 附加上下文键日志

`codex.additional_context_key` 会在每次请求或 steer 被接受时，为每个提交的键记录一个事件（`key_source=additional_context`）；在每次构建 WorldState 时，为每个已注册的 section 记录一个事件（`key_source=world_state`）。无论 getter 开启还是关闭，这两条路径都会记录日志。提交的键与 section 可以同名。生成的键索引不计为一次提交。

扩展 section 始终报告 `can_defer=false`，这样即使它们不输出任何文本，其检查点也能推进。

要查找覆盖缺口，请筛选 `can_defer=true`，并按 `slug` 和 `selection` 分组。受保护的 section 报告 `can_defer=false`，并且始终使用正常渲染，即使目录中没有列出它们。`listed` 和 `unlisted` 描述是否属于已配置的列表。`missing_list` 表示该字段不存在或为 null。当 `getter_enabled=true` 时，只有符合条件且未列出或未配置的键才能被延迟。

`value_bytes` 是所提交的值在截断前的精确 UTF-8 长度，空值记为零。WorldState section 没有提交的值，因此省略该字段。记录日志绝不会渲染 section。该事件包含键、客户端和会话元数据，以及可用的用户 ID 和账户 ID，但不包含值、条目名称和电子邮件地址。键不会进入指标标签。

### Skill 调用日志

`codex.skill_invocation` 记录显式的 skill 注入和检测到的隐式使用，包括通过 skills 工具进行的读取。它包含 `skill.name`、`skill.invocation_type`（`explicit` 或 `implicit`）、`conversation.id`、`turn.id`、模型和客户端元数据，以及可用的 `skill.scope`、`skill.plugin_id`、`user.id` 和 `user.account_id`。用户 ID 标识已通过身份验证的 ChatGPT 用户；账户 ID 标识工作区。缺失的身份字段会被省略，使用 API 密钥身份验证时的用户 ID 也是如此。

该事件不包含 skill 内容、描述、资源路径、电子邮件地址、提示词、工具参数和工具输出。它报告的是检测到的使用，而不是任务成功完成。基于 shell 的隐式检测是尽力而为的，并在一个回合内按 skill 去重；显式注入与随后的隐式访问是不同的事件。Skill 工具读取保持其现有的调用行为。

Skill 事件使用现有的 OTEL 日志导出器，当 `otel.exporter` 指向 OTLP HTTP 或 gRPC 目标时会自动包含在内。默认的 `otel.exporter = "none"` 不导出任何日志。不需要额外配置，也不需要为 skill 事件单独选择启用；该目标同样会收到其他现有的日志事件。

```toml
[otel]
exporter = { otlp-http = { endpoint = "https://collector.example.com/v1/logs", protocol = "json" } }
```

### 智能体响应日志

配合 OTLP HTTP 或 gRPC 日志导出器设置 `otel.log_agent_responses = true`，即可为明确标记为 `final_answer` 的已完成助手消息发出 `codex.agent_response`。默认值为 false，且独立于 `otel.log_user_prompt`；禁用响应日志时不会发出任何事件。主智能体和派生的任务智能体都包含在内。内部/审查/压缩/记忆智能体、评述（commentary）、未标记的消息、流式增量、工具生成的异步消息和历史重放均不包含在内。计划会被保留，而记忆引用标记会从导出的副本中移除，不改变已存储的回答。

选择启用后，可能敏感的响应文本会被导出到你的日志目标，包括主回答中没有的子智能体工作内容。文本只发送到日志，上限为 65,536 个 UTF-8 字节并在字符边界处截断，且不附带截断提示。`response_length` 是移除引用后的原始字节数，`response_truncated` 表示是否因该上限而移除了文本。这个仅用于日志的 target 会被排除在追踪导出、本地状态日志和反馈日志缓冲区之外。

事件包含标准会话属性、`agent.type`（`main` 或 `subagent`）、`turn.id` 和 `item.id`。`conversation.id` 标识发出事件的线程。可用的谱系信息包括 `parent.conversation.id`、`parent.turn.id`、`root.turn.id` 和 `initiating.agent.path`。父会话是结构上的所有者；父回合是触发者，可能属于另一个智能体。二者不保证是匹配的一对，也不是受支持的 Compliance API 关联方式。即使回合随后失败，也会记录完成事件。同一回合内重复的条目完成会被抑制；投递保持现有的尽力而为导出器行为，不保证恰好一次。

`AgentResponseLogger` 负责过滤、文本准备和每回合去重。Core 提供已完成的原始条目和步骤归属，并将该 logger 保留在现有的回合扩展数据中；它不负责响应日志策略。

### Guardian 评估日志

配合 OTLP HTTP 或 gRPC 日志导出器设置 `otel.log_guardian_assessments = true`，即可在同步 Guardian 审查结束后发出 `codex.guardian_assessment`。默认值为 false。事件包含被审查的会话、回合、审查和目标条目的 ID、状态、风险级别、用户授权和理由。对于已完成的模型评估，`outcome` 为 `allow` 或 `deny`；对于审查错误、超时和取消，包括失败即拒绝的情形，则没有该字段。低风险批准可能包含审查器的通用回退说明。

理由可能包含敏感内容。导出的副本上限为 65,536 个 UTF-8 字节，并在字符边界处截断；`rationale_length` 记录原始字节数，`rationale_truncated` 表示是否发生截断。这个仅用于日志的 target 会被排除在追踪导出、本地状态日志和反馈日志缓冲区之外。这不会向主模型的会话添加内容，也不会授予其日志读取权限。缓存的 V2 批准不会产生同步评估，因此不包含在内。投递使用现有的尽力而为 OTLP 导出器。

## 指标（OTLP 或内存）

模式：

- OTLP：通过 OpenTelemetry OTLP 导出器（HTTP 或 gRPC）导出指标。
- 内存：通过 `opentelemetry_sdk::metrics::InMemoryMetricExporter` 记录，用于测试/断言；调用 `shutdown()` 进行刷新。

直方图只需记录一次。OTLP 提供方会保留原有的固定桶（包括自定义边界），并额外导出一个以 2 为底的指数直方图，其名称在度量部分之前带有 `v2`。例如 `codex.tool.call.v2.duration_ms`、`codex.turn.v2.token_usage` 和 `exec_server_request_v2_duration_seconds`。这两个版本使用独立的 reader，导出间隔相同，并共享 OTLP 传输。它们在不同的请求中到达，先后顺序不定，因此收集器可以单独拒绝指数直方图。请一次只查询一个版本，以免重复计数。内置的 Statsig 排除规则对两种名称都适用。宿主拥有的全局 meter 自行选择聚合方式。

配置的 OTLP 指标导出器（HTTP 或 gRPC）默认使用 delta 时间性。对于要求累积指标的后端，请设置 `OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE=cumulative`。取值 `delta`、`cumulative` 和 `lowmemory` 不区分大小写；未设置、为空或无法识别的值保持 delta 默认值。此设置不会改变内置 Statsig 导出器或按需运行时快照。

`codex-otel` 还提供 `OtelExporter::Statsig`，这是使用 Codex 内部默认值将 OTLP/HTTP JSON 指标导出到 Statsig 的简写方式。

Statsig 摄取（OTLP/HTTP JSON）示例：

```rust
use codex_otel::config::{OtelExporter, OtelHttpProtocol};

let metrics = MetricsClient::new(MetricsConfig::otlp(
    "dev",
    "codex-cli",
    env!("CARGO_PKG_VERSION"),
    OtelExporter::OtlpHttp {
        auth: None,
        endpoint: "https://api.statsig.com/otlp".to_string(),
        headers: std::collections::HashMap::from([(
            "statsig-api-key".to_string(),
            std::env::var("STATSIG_SERVER_SDK_SECRET")?,
        )]),
        protocol: OtelHttpProtocol::Json,
        tls: None,
    },
))?;

metrics.counter("codex.session_started", 1, &[("source", "tui")])?;
metrics.histogram("codex.request_latency", 83, &[("route", "chat")])?;
```

内存（测试）：

```rust
let exporter = InMemoryMetricExporter::default();
let metrics = MetricsClient::new(MetricsConfig::in_memory(
    "test",
    "codex-cli",
    env!("CARGO_PKG_VERSION"),
    exporter.clone(),
))?;
metrics.counter("codex.turns", 1, &[("model", "gpt-5.1")])?;
metrics.shutdown()?; // flushes in-memory exporter
```

## WebSocket 续接

`codex.websocket.continuation` 统计 `response.create` 的发送尝试次数，包括失败的发送。它携带现有的会话标签，以及 `mode`（`incremental`/`full`）、`phase`（`warmup`/`generation`）和 `reason`：

| 原因                  | 含义                                                          |
| --------------------- | ------------------------------------------------------------- |
| `incremental`         | 发送上一个响应 ID 和新输入。                                  |
| `no_previous_request` | 全新客户端的首个请求。                                        |
| `restored_history`    | 加载恢复或分叉的历史后的首个请求。                            |
| `connection_closed`   | 观察到上一个 socket 关闭后发送完整输入。                      |
| `other`               | 因其他原因发送完整输入，例如输入/设置已更改或响应状态不可用。 |

按 socket 统计的后端指标会将重连后的重新发送标记为 `initial`；此客户端指标则会在重连失败和回合边界之间保留首个重置原因。请将预热（`generate=false`）计算在内，预热可能会在增量生成之前发送完整输入。关闭可能是有意的；恢复的历史包括手动恢复/分叉。该指标衡量的是客户端发送尝试，而不是断连率或引擎缓存复用。

## 追踪上下文

追踪传播辅助函数与会话事件发射器保持独立：

```rust
use codex_otel::current_span_w3c_trace_context;
use codex_otel::set_parent_from_w3c_trace_context;
```

## 关闭

- `OtelProvider::shutdown()` 停止 OTEL 导出器。
- `SessionTelemetry::shutdown_metrics()` 刷新并关闭指标提供方。

两者都是可选的，因为 drop 时会尽力执行关闭；但显式调用可以确保确定性的刷新（若刷新未能及时完成，则返回关闭错误）。
