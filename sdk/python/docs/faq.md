# 常见问题

## Python SDK 是否稳定？

`openai-codex` 会发布稳定版本。使用 `pip install openai-codex` 安装最新稳定版本。

## SDK 为什么要安装运行时包？

稳定的 CLI 发布会以相同版本发布 SDK，并精确固定运行时版本。CLI 预发布版本不会触发 Python 包发布。独立的 SDK beta 版本仍可使用不同的版本号手动发布，但必须固定一个兼容的运行时。该依赖会自动安装。发布和重试说明请参阅 [Python SDK 发布](../RELEASING.md)。

## 线程与回合

- `Thread` 是会话状态。
- `Turn` 是该线程内的一次模型执行。
- 多回合聊天是指在同一个 `Thread` 上进行多个回合。

## `run()` 与 `stream()`

- `Thread.run(...)` 启动一个回合并返回 `TurnResult`。
- `TurnHandle.run()` / `AsyncTurnHandle.run()` 消费现有回合句柄的事件，并返回相同的 `TurnResult` 结构。
- `TurnHandle.stream()` / `AsyncTurnHandle.stream()` 产出原始通知（`Notification`），使你可以逐个事件作出响应。

大多数应用选择 `run()`。进度 UI、自定义超时逻辑或自定义解析选择 `stream()`。

## 同步与异步客户端

- `Codex` 是同步公共 API。
- `AsyncCodex` 是相同公共 API 结构的异步版本。
- 异步代码优先使用 `async with AsyncCodex()`。这是显式启动/关闭的标准方式，`AsyncCodex` 会在进入上下文或首次 await API 调用时延迟初始化。

如果你的应用本身不是异步的，请继续使用 `Codex`。

## 如何传递不受信任的外部内容？

对于来自其他智能体、工具或应用程序的消息，请使用 `ExternalMessage`：

```python
from openai_codex import ExternalMessage

result = thread.run(ExternalMessage(
    tool_name="notifications",
    namespace="slack",
    content="Deployment notification: the staging checks failed.",
))
```

该内容具有工具级权限，低于用户指令和开发者指令。它不会授权操作，也不会批准请求。请单独确立用户的任务，并保持线程的沙箱和审批策略不变。普通字符串和 `TextInput` 表示用户输入。

外部消息会启动一个回合，或加入活动的常规回合，并保留在历史记录中。请将其作为全部输入传给 `thread.run(...)` 或 `thread.turn(...)`；异步方法接受相同的对象。请参阅 [API 参考](api-reference.md#externalmessage)和[可运行示例](../examples/16_external_message)。

外部消息以及新的 `include_turns`、`turn_service_tier` 和 `source` 选项需要 CLI 0.151.0 或更高版本。如果自定义可执行文件过旧，SDK 会在发送请求之前引发 `CodexError`。请升级该可执行文件，或使用随匹配的 SDK 版本安装的运行时。

## `include_turns=False` 会移除会话的上下文吗？

不会。在 `thread_resume(...)` 和 `thread_fork(...)` 上，它只是跳过将回合历史加载到服务器响应中。省略它会保留服务器的现有默认行为。可使用 `thread.read(include_turns=True)` 获取已保存的历史。

## 如何只更改一个回合的服务层级？

将 `turn_service_tier=` 传给 `thread.run(...)` 或 `thread.turn(...)`。`None` 继承线程设置，`"default"` 选择标准速度。该覆盖仅在启动新回合时适用。如果你还想更改线程对后续回合的设置，请使用 `service_tier=`。

这些方法上的 `source=` 只标记该回合由什么发起。它不会调度工作，也不会授予权限，并且在加入活动回合时会被忽略。

## 如何登录？

- `login_api_key(...)` 使用 API 密钥立即进行身份验证。
- `login_chatgpt()` 启动浏览器登录，并返回带有 `auth_url` 的句柄。
- `login_chatgpt_device_code()` 启动设备代码登录，并返回带有 `verification_url` 和 `user_code` 的句柄。
- 交互式句柄提供 `wait()` 用于等待匹配的 `account/login/completed` 通知，并提供 `cancel()` 用于停止该次尝试。
- `account()` 读取当前账户状态，`logout()` 清除该状态。

## 公共 kwargs 使用 snake_case

公共 API 的关键字名称使用 snake_case。SDK 在底层仍会将其映射为传输格式的 camelCase。

如果你正在迁移旧代码，请更新以下名称：

- `approvalPolicy` -> `approval_policy`
- `baseInstructions` -> `base_instructions`
- `developerInstructions` -> `developer_instructions`
- `modelProvider` -> `model_provider`
- `modelProviders` -> `model_providers`
- `sortKey` -> `sort_key`
- `sourceKinds` -> `source_kinds`
- `outputSchema` -> `output_schema`

## 如何选择沙箱访问权限？

对线程和回合使用相同的 `sandbox=` 关键字：

```python
from openai_codex import Sandbox

thread = codex.thread_start(sandbox=Sandbox.workspace_write)
result = thread.run("Review only.", sandbox=Sandbox.read_only)
```

预设如下：

- `Sandbox.read_only`：读取文件，不允许写入。
- `Sandbox.workspace_write`：已记录信任决定的项目的常规默认值；可读取文件，并可在工作区和配置的可写根目录内写入。
- `Sandbox.full_access`：运行时不受文件系统访问限制。

省略 `sandbox=` 时，Codex 使用其配置的默认值。回合沙箱覆盖适用于该回合及后续回合。

## 为什么只有 `thread_start(...)` 和 `thread_resume(...)`？

公共 API 只保留显式的生命周期调用：

- `thread_start(...)` 用于创建新线程
- `thread_resume(thread_id, ...)` 用于继续现有线程

这避免了用重复的方式执行同一操作，并使行为保持明确。

## 为什么构造函数会失败？

`Codex()` 是立即初始化的：它在 `__init__` 中启动传输并调用 `initialize`。

常见原因：

- 安装不完整，缺少固定版本的 `openai-codex-cli-bin` 依赖
- 本地 `codex_bin` 覆盖项指向不存在的文件
- 自定义的本地 Codex 可执行文件不支持正在使用的 SDK 操作

## 为什么回合会“挂起”？

只有当该回合 ID 对应的 `turn/completed` 到达时，回合才算完成。

- `run()` 会自动等待该通知。
- 使用 `stream()` 时，请持续消费通知直到完成。

## 如何安全地重试？

对于暂时性过载失败（`ServerBusyError`），请使用 `retry_on_overload(...)`。

不要盲目重试所有错误。对于 `InvalidParamsError` 或 `MethodNotFoundError`，请修正输入，或使用 SDK 固定的运行时。

## 常见陷阱

- 希望保持连续性，却为每个提示词启动新线程。
- 忘记调用 `close()`（或未使用上下文管理器）。
- 从实时的 start/completed 载荷中读取 `Turn.items`，而不是使用 `TurnResult.items`。
- 错误地混用 SDK 输入类和原始字典。
