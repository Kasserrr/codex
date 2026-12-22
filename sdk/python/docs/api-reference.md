# OpenAI Codex Python SDK - API 参考

`openai_codex` 面向 Codex 工作流的公共接口。

回合流按回合 ID 路由，因此一个客户端可以并发消费多个活跃回合。
启动线程时默认使用 `ApprovalMode.auto_review`；启动回合时可接受可选的 `approval_mode` 覆盖值。

## 包入口

```python
from openai_codex import (
    Codex,
    AsyncCodex,
    CodexConfig,
    ApprovalMode,
    Sandbox,
    ChatgptLoginHandle,
    DeviceCodeLoginHandle,
    AsyncChatgptLoginHandle,
    AsyncDeviceCodeLoginHandle,
    Thread,
    AsyncThread,
    TurnHandle,
    AsyncTurnHandle,
    TurnResult,
    Input,
    InputItem,
    RunInput,
    TextInput,
    ImageInput,
    LocalImageInput,
    SkillInput,
    MentionInput,
    ExternalMessage,
)
from openai_codex.types import (
    Account,
    AccountLoginCompletedNotification,
    CancelLoginAccountResponse,
    CancelLoginAccountStatus,
    GetAccountResponse,
    InitializeResponse,
    Personality,
    ThreadItem,
    ThreadTokenUsage,
    TurnError,
    TurnStatus,
)
```

- 版本：`openai_codex.__version__`
- 需要 Python >= 3.10
- 公共的 Codex 协议值类型和事件类型位于 `openai_codex.types`

## Codex（同步）

```python
Codex(config: CodexConfig | None = None)
```

属性/方法：

- `metadata -> InitializeResponse`
- `close() -> None`
- `login_api_key(api_key: str) -> None`
- `login_chatgpt() -> ChatgptLoginHandle`
- `login_chatgpt_device_code() -> DeviceCodeLoginHandle`
- `account(*, refresh_token: bool = False) -> GetAccountResponse`
- `logout() -> None`
- `thread_start(*, approval_mode=ApprovalMode.auto_review, base_instructions=None, config=None, cwd=None, developer_instructions=None, ephemeral=None, model=None, model_provider=None, personality=None, sandbox: Sandbox | None = None) -> Thread`
- `thread_list(*, archived=None, cursor=None, cwd=None, limit=None, model_providers=None, sort_key=None, source_kinds=None) -> ThreadListResponse`
- `thread_resume(thread_id: str, *, approval_mode=None, base_instructions=None, config=None, cwd=None, developer_instructions=None, include_turns: bool | None = None, model=None, model_provider=None, personality=None, sandbox: Sandbox | None = None, service_tier=None) -> Thread`
- `thread_fork(thread_id: str, *, approval_mode=None, base_instructions=None, config=None, cwd=None, developer_instructions=None, ephemeral=None, include_turns: bool | None = None, model=None, model_provider=None, sandbox: Sandbox | None = None, service_tier=None) -> Thread`
- `thread_archive(thread_id: str) -> ThreadArchiveResponse`
- `thread_unarchive(thread_id: str) -> Thread`
- `models(*, include_hidden: bool = False) -> ModelListResponse`

上下文管理器：

```python
with Codex() as codex:
    ...
```

`thread_resume(...)` 和 `thread_fork(...)` 接受 `include_turns`，用于控制服务器是否将回合历史加载到其响应中。`False` 会跳过这项工作；`True` 则会请求加载。省略该选项或传入 `None` 会保留服务器的默认行为。这不会从模型的上下文中移除历史记录。两个方法都返回线程句柄；使用 `thread.read(include_turns=True)` 可获取其历史记录。

<a id="deprecated-personality-selection"></a>

### 已弃用的 personality 选择

`thread_start(...)`、`thread_resume(...)` 以及线程的 `run(...)` 和 `turn(...)` 为了兼容性仍接受 `personality`。当前的 app-server 接受 `Personality.friendly` 和 `Personality.pragmatic`，但它们不再选择风格；语气由模型指令定义。

使用 Python 的 `None` 或省略该选项会使其保持未设置状态。显式的 `Personality.none`（线上传输值为 `"none"`）会在 Codex 下一次根据模型目录准备指令时（例如启动线程或切换模型时）移除字面的 `# Personality` 小节。它不会更改显式提供的基础指令，也不会在恢复线程或启动回合时改写现有线程的指令。这两个旧值中的任意一个都可以替换先前的 `Personality.none` 设置，并作用于之后的模型指令。旧的 `features.personality` 标志会被忽略。

`models(...)` 返回的模型为了兼容性仍会暴露 `supports_personality`。该字段已弃用，在当前的 app-server 上始终为 `False`；它描述的是可选择的 personality，而不是单独的 `Personality.none` 停用选项。

## AsyncCodex（异步对应版本）

```python
AsyncCodex(config: CodexConfig | None = None)
```

推荐用法：

```python
async with AsyncCodex() as codex:
    ...
```

`AsyncCodex` 采用惰性初始化。进入上下文是标准方式，因为它能确保启动和关闭明确配对。

属性/方法：

- `metadata -> InitializeResponse`
- `close() -> Awaitable[None]`
- `login_api_key(api_key: str) -> Awaitable[None]`
- `login_chatgpt() -> Awaitable[AsyncChatgptLoginHandle]`
- `login_chatgpt_device_code() -> Awaitable[AsyncDeviceCodeLoginHandle]`
- `account(*, refresh_token: bool = False) -> Awaitable[GetAccountResponse]`
- `logout() -> Awaitable[None]`
- `thread_start(*, approval_mode=ApprovalMode.auto_review, base_instructions=None, config=None, cwd=None, developer_instructions=None, ephemeral=None, model=None, model_provider=None, personality=None, sandbox: Sandbox | None = None) -> Awaitable[AsyncThread]`
- `thread_list(*, archived=None, cursor=None, cwd=None, limit=None, model_providers=None, sort_key=None, source_kinds=None) -> Awaitable[ThreadListResponse]`
- `thread_resume(thread_id: str, *, approval_mode=None, base_instructions=None, config=None, cwd=None, developer_instructions=None, include_turns: bool | None = None, model=None, model_provider=None, personality=None, sandbox: Sandbox | None = None, service_tier=None) -> Awaitable[AsyncThread]`
- `thread_fork(thread_id: str, *, approval_mode=None, base_instructions=None, config=None, cwd=None, developer_instructions=None, ephemeral=None, include_turns: bool | None = None, model=None, model_provider=None, sandbox: Sandbox | None = None, service_tier=None) -> Awaitable[AsyncThread]`
- `thread_archive(thread_id: str) -> Awaitable[ThreadArchiveResponse]`
- `thread_unarchive(thread_id: str) -> Awaitable[AsyncThread]`
- `models(*, include_hidden: bool = False) -> Awaitable[ModelListResponse]`

[已弃用的 personality 选择](#deprecated-personality-selection)中的说明同样适用于异步方法和模型结果。

异步上下文管理器：

```python
async with AsyncCodex() as codex:
    ...
```

## 登录句柄

### ChatgptLoginHandle / AsyncChatgptLoginHandle

- `login_id: str`
- `auth_url: str`
- `wait() -> AccountLoginCompletedNotification`
- `cancel() -> CancelLoginAccountResponse`

异步句柄的方法返回 awaitable。

### DeviceCodeLoginHandle / AsyncDeviceCodeLoginHandle

- `login_id: str`
- `verification_url: str`
- `user_code: str`
- `wait() -> AccountLoginCompletedNotification`
- `cancel() -> CancelLoginAccountResponse`

异步句柄的方法返回 awaitable。

`wait()` 只消费与其对应的登录尝试相匹配的完成通知。API 密钥登录是同步完成的，不返回句柄。

## Thread / AsyncThread

`Thread` 和 `AsyncThread` 具有相同的结构和用途。

### Thread

- `run(input: RunInput, *, approval_mode=None, cwd=None, effort=None, model=None, output_schema=None, personality=None, sandbox: Sandbox | None = None, service_tier=None, source=None, summary=None, turn_service_tier=None) -> TurnResult`
- `turn(input: RunInput, *, approval_mode=None, cwd=None, effort=None, model=None, output_schema=None, personality=None, sandbox: Sandbox | None = None, service_tier=None, source=None, summary=None, turn_service_tier=None) -> TurnHandle`
- `read(*, include_turns: bool = False) -> ThreadReadResponse`
- `set_name(name: str) -> ThreadSetNameResponse`
- `compact() -> ThreadCompactStartResponse`

### AsyncThread

- `run(input: RunInput, *, approval_mode=None, cwd=None, effort=None, model=None, output_schema=None, personality=None, sandbox: Sandbox | None = None, service_tier=None, source=None, summary=None, turn_service_tier=None) -> Awaitable[TurnResult]`
- `turn(input: RunInput, *, approval_mode=None, cwd=None, effort=None, model=None, output_schema=None, personality=None, sandbox: Sandbox | None = None, service_tier=None, source=None, summary=None, turn_service_tier=None) -> Awaitable[AsyncTurnHandle]`
- `read(*, include_turns: bool = False) -> Awaitable[ThreadReadResponse]`
- `set_name(name: str) -> Awaitable[ThreadSetNameResponse]`
- `compact() -> Awaitable[ThreadCompactStartResponse]`

`run(...)` 是适用于常见情形的便捷方式。它接受与 `turn(...)` 相同的输入和选项，持续消费通知直至完成，并返回一个小型结果对象，其中包含：

- `id: str`
- `status: TurnStatus`
- `error: TurnError | None`
- `started_at: int | None`
- `completed_at: int | None`
- `duration_ms: int | None`
- `final_response: str | None`
- `items: list[ThreadItem]`
- `usage: ThreadTokenUsage | None`

如果回合结束时没有最终答案或不带阶段（phase）的助手消息条目，则 `final_response` 为 `None`。

如果需要在收集回合结果之前进行底层回合控制（`stream()`、`steer()`、`interrupt()`），请使用 `turn(...)`。

### 回合选项

以下选项在同步和异步的 `run(...)` 与 `turn(...)` 上行为相同：

| 选项                                      | 行为                                                                                                                                           |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `personality: Personality \| None = None` | `Personality.friendly` 和 `Personality.pragmatic` 已弃用，不再选择风格。请参阅[已弃用的 personality 选择](#deprecated-personality-selection)。 |
| `service_tier: str \| None = None`        | 为当前回合及后续回合设置线程的服务层级。                                                                                                       |
| `turn_service_tier: str \| None = None`   | 仅为新启动的回合覆盖服务层级。`None` 继承线程设置；`"default"` 选择标准速度。不会更改线程默认值；当输入加入活跃回合时会被忽略。                |
| `source: str \| None = None`              | 标记发起新回合的调用方，例如 `"review_ui"`。这是元数据；它不会调度工作，也不会授予权限。当输入加入活跃回合时会被忽略。                         |

`ExternalMessage`、`turn_service_tier`、`source` 以及在恢复/分叉时显式使用 `include_turns` 需要 Codex CLI 0.151.0 或更高版本。旧版运行时会忽略这些选项，因此 SDK 会在向其发送这些选项之前抛出 `CodexError`。已发布的 SDK 版本会自动安装匹配的运行时；使用 `CodexConfig.codex_bin` 时，请选择兼容的可执行文件。对于没有版本号的本地构建，会在发送这些选项之前，对照其实验性 schema 进行惰性检查。自定义的 `launch_args_override` 必须报告受支持的版本。

## 沙箱

在线程生命周期方法和回合上统一使用 `sandbox=`：

```python
from openai_codex import Codex, Sandbox

with Codex() as codex:
    thread = codex.thread_start(sandbox=Sandbox.workspace_write)
    result = thread.run("Review the diff only.", sandbox=Sandbox.read_only)
```

预设：

- `Sandbox.read_only`：读取文件，但不允许写入。
- `Sandbox.workspace_write`：对于已记录信任决定的项目，这是通常的默认值；可读取文件，并在工作区和已配置的可写根目录内写入。
- `Sandbox.full_access`：在没有文件系统访问限制的情况下运行。

省略 `sandbox=` 时，Codex 使用其配置的默认值。传给 `run(...)` 或 `turn(...)` 的沙箱会应用于该回合及后续回合。

## TurnHandle / AsyncTurnHandle

`thread.turn(...)` 句柄从该调用发送请求时开始接收事件。
其他句柄从加入时开始接收；如需更早的历史记录，请使用 `thread.read(include_turns=True)`。

### TurnHandle

- `steer(input: str | Input) -> TurnSteerResponse`
- `interrupt() -> TurnInterruptResponse`
- `stream() -> Iterator[Notification]`
- `run() -> TurnResult`

行为说明：

- `stream()` 和 `run()` 只消费其自身回合 ID 的通知
- 一个 `Codex` 实例可以并发流式处理多个活跃回合

### AsyncTurnHandle

- `steer(input: str | Input) -> Awaitable[TurnSteerResponse]`
- `interrupt() -> Awaitable[TurnInterruptResponse]`
- `stream() -> AsyncIterator[Notification]`
- `run() -> Awaitable[TurnResult]`

行为说明：

- `stream()` 和 `run()` 只消费其自身回合 ID 的通知
- 一个 `AsyncCodex` 实例可以并发流式处理多个活跃回合

## 输入

```python
@dataclass class TextInput: text: str
@dataclass class ImageInput: url: str
@dataclass class LocalImageInput: path: str
@dataclass class SkillInput: name: str; path: str
@dataclass class MentionInput: name: str; path: str

InputItem = TextInput | ImageInput | LocalImageInput | SkillInput | MentionInput
Input = list[InputItem] | InputItem
RunInput = Input | str | ExternalMessage
```

使用 `ImageInput` 时，请传入 base64 编码的 `data:image/...` URL。HTTP 和 HTTPS 图片 URL 已弃用；请改为下载远程图片，并通过 `LocalImageInput` 传入其本地路径。

在任何接受回合输入的地方，都可以使用普通的 `str` 作为 `TextInput(...)` 的简写：`thread.run("...")`、`thread.turn("...")` 和 `turn.steer("...")`。

### ExternalMessage

`ExternalMessage` 提供来自其他智能体、工具或应用程序的**不受信任的内容**。这些内容以工具级权限到达模型，低于用户指令和开发者指令。它不构成用户授权或审批。请使线程的沙箱和审批策略与用户已授权的工作相适应。

```python
from openai_codex import ExternalMessage

message = ExternalMessage(
    tool_name="notifications",
    namespace="slack",
    content="Deployment notification: the staging checks failed.",
)
result = thread.run(message)
```

| 字段                            | 含义                                                                                                                                     |
| ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `tool_name: str`                | 必填，投递该消息的工具或应用程序的名称，不能为空。                                                                                       |
| `content`                       | 必填，可以是文本，也可以是由结构化内容字典或生成的 `FunctionCallOutputContentItem` 模型组成的序列。结构化图片内容要求使用内联 data URL。 |
| `namespace: str \| None = None` | 可选，工具名称的命名空间。                                                                                                               |

将单个 `ExternalMessage` 作为完整输入传给 `run(...)` 或 `turn(...)`。线程空闲时，它会启动一个回合；否则会加入活跃的常规回合。它在已保存的历史记录和条目通知中显示为 `functionCallOutput` 条目，并保留工具级权限。不需要先前的工具调用或调用 ID。工具名称和命名空间用于标识来源；它们不能证明来源的身份，也不代表拥有执行操作的许可。

当消息加入活跃回合时，两个句柄都可以独立地流式接收或收集结果。加入的句柄会先收到先前已完成的条目和最新用量，随后收到实时通知。已被消费的瞬时事件（例如 token 增量）会被丢弃。两个句柄都会收集完整结果，关闭其中一个流时，另一个仍保持活跃。

异步调用使用相同的对象：

```python
result = await async_thread.run(message)
```

使用 `await async_thread.turn(message)` 可获取用于流式处理和中断的句柄。`ExternalMessage` 不能混入用户输入列表。`TurnHandle.steer(...)` 接受用户输入；要向活跃回合投递外部消息，请使用 `thread.turn(message)`。

有关先发出用户请求、随后收到外部通知的示例，请参阅[外部消息示例](../examples/16_external_message)。

## 公共类型

SDK 包装器尽可能返回和接受公共的 Codex 协议模型：

```python
from openai_codex.types import (
    Account,
    AccountLoginCompletedNotification,
    CancelLoginAccountResponse,
    CancelLoginAccountStatus,
    GetAccountResponse,
    ThreadReadResponse,
    Turn,
    TurnStatus,
)
```

### 通知和生成的模型

已知通知具有带类型的 `Notification.payload` 值，包括身份验证恢复、线程队列/项目变更、线程回退以及实时条目更新。`Notification.payload` 类型涵盖所有已注册的事件。未知方法和未通过验证的载荷仍会产生 `UnknownNotification`，原始数据位于 `.params` 中。当某个事件获得带类型的载荷后，请读取其具名字段，而不是 `.params`。

返回的模型包括当前 CLI 的线程元数据、更丰富的回合错误以及 `functionCallOutput` 历史条目。直接导入生成的 `HookMetadata` 的代码必须通过 `.root` 访问处理程序，检查其 `handler_type`，然后读取该处理程序对应的字段。例如，只有 `"command"` 处理程序才有 `command` 字段。这反映了 app-server 中相互独立的命令、MCP 工具、提示词和智能体 hook 变体。

## 重试与错误

```python
from openai_codex import (
    retry_on_overload,
    JsonRpcError,
    MethodNotFoundError,
    InvalidParamsError,
    ServerBusyError,
    is_retryable_error,
)
```

- `retry_on_overload(...)` 使用指数退避 + 抖动重试瞬时过载错误。
- `is_retryable_error(exc)` 检查异常是否为瞬时/类似过载的错误。

## 示例

```python
from openai_codex import Codex

with Codex() as codex:
    thread = codex.thread_start(model="gpt-5.4", config={"model_reasoning_effort": "high"})
    result = thread.run("Say hello in one sentence.")
    print(result.final_response)
```
