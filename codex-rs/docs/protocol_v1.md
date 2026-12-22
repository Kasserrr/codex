[protocol.rs](../protocol/src/protocol.rs) 和 [agent.rs](../core/src/agent.rs) 中所定义协议的概览。

本文档的目标是定义系统中使用的术语，并说明系统的预期行为。

注意：代码可能与本规范不完全一致。在本规范经过评审之后，还需要做一些小的改动，这些改动不会改变现有 TUI 的功能。

## 实体

以下是存在于 codex 后端的实体。本节旨在建立术语表，并为 `Codex` 核心系统构建共同的心智模型。

0. `Model`
   - 在我们的场景中，这是 Responses REST API
1. `Codex`
   - codex 的核心引擎
   - 在本地运行，可以位于后台线程或单独的进程中
   - 通过一对队列进行通信 – SQ（Submission Queue，提交队列）/ EQ（Event Queue，事件队列）
   - 接收用户输入，向 `Model` 发起请求，执行命令并应用补丁。
2. `Session`
   - `Codex` 的当前配置和状态
   - `Codex` 启动时没有 `Session`，由 `Op::ConfigureSession` 进行初始化，它应该是 UI 发送的第一条消息。
   - 可以通过再次调用 `Op::ConfigureSession` 重新配置当前 `Session`。
   - 重新配置会话时，任何正在运行的执行都会被中止。
3. `Task`
   - `Task` 是 `Codex` 响应用户输入而执行的工作。
   - `Session` 同一时间最多运行一个 `Task`。
   - 收到用户回合输入时会启动一个 `Task`
   - 由一系列 `Turn` 组成
   - `Task` 会一直执行，直到：
     - `Model` 完成任务，且没有可供输入到下一个 `Turn` 的输出
     - 新的用户回合输入中止当前任务并启动一个新任务
     - UI 使用 `Op::Interrupt` 中断
     - 遇到致命错误，例如 `Model` 连接超过重试上限
     - 因等待用户审批而阻塞（执行命令或补丁）
4. `Turn`
   - `Task` 中的一次迭代循环，包括：
     - 向 `Model` 发起请求 -（初始时）提示词 +（可选）`last_response_id`，或（循环中）上一回合的输出
     - `Model` 通过 SSE 流式返回响应，这些响应会被持续收集，直到收到 "completed" 消息且 SSE 终止
     - 然后 `Codex` 执行 `Model` 返回的命令、应用其返回的补丁，并输出其返回的消息
     - 必要时暂停以请求审批
   - 一个 `Turn` 的输出是下一个 `Turn` 的输入
   - 没有产生输出的 `Turn` 会终止 `Task`

术语“UI”指驱动 `Codex` 的应用程序。它可以是供用户操作的类聊天 CLI / TUI 界面，也可以是 VSCode 扩展之类的 GUI 界面。UI 位于 `Codex` 外部，因为 `Codex` 的设计意图就是可由任意 UI 实现来操作。

当一个 `Turn` 完成时，来自 `Model` 最终 `response.completed` 消息的 `response_id` 会存储在 `Session` 状态中，以便在下一个用户回合到来时恢复该线程。`response_id` 也会在 `EventMsg::TurnComplete` 中返回给 UI；在之后的用户回合中提供该值，即可从更早的位置分叉该线程。

由于同一时间只能运行 1 个 `Task`，对于并行任务，建议为每个工作线程运行一个单独的 `Codex`。

## 接口

- `Codex`
  - 通过 `SQ`（提交队列）和 `EQ`（事件队列）与 UI 通信。
- `Submission`
  - 这些是在 `SQ` 上发送的消息（UI -> `Codex`）
  - 带有一个由 UI 提供的字符串 ID，称为 `sub_id`
  - `Op` 指所有可能的 `Submission` 载荷构成的枚举
  - 在当前代码库中，它们主要是进程内的 Rust 类型，而不是稳定的 serde 线上传输契约
    - 该枚举为 `non_exhaustive`；将来可能会添加变体
- `Event`
  - 这些是在 `EQ` 上发送的消息（`Codex` -> UI）
  - 每个 `Event` 都有一个非唯一的 ID，与启动当前任务的用户回合 op 的 `sub_id` 一致。
  - `EventMsg` 指所有可能的 `Event` 载荷构成的枚举
    - 该枚举为 `non_exhaustive`；将来可能会添加变体
    - 应当预期，随着时间推移会添加新的 `EventMsg` 变体，以公开有关模型操作的更详细信息。

有关 `Op` 和 `EventMsg` 变体的完整文档，请参阅 [protocol.rs](../protocol/src/protocol.rs)。部分载荷类型示例：

- `Op`

  - `Op::UserTurn` – 来自用户、用于启动 `Turn` 的任何输入，包含完整的单回合上下文，例如 cwd、模型、沙箱、审批策略和可选的 `approvals_reviewer`
  - `Op::Interrupt` – 中断正在运行的回合
  - `Op::ExecApproval` – 批准或拒绝代码执行

- `EventMsg`
  - `EventMsg::AgentMessage` – 来自 `Model` 的消息
  - `EventMsg::AgentMessageContentDelta` – 流式输出的助手文本
  - `EventMsg::PlanDelta` – 当模型在计划模式下输出 `<proposed_plan>` 块时，流式输出的拟议计划文本
  - `EventMsg::ExecApprovalRequest` – 请求用户批准执行某条命令
  - `EventMsg::RequestUserInput` – 为某次工具调用请求用户输入（问题可以包含选项，并可用 `isOther` 添加一个自由输入选项）
  - `EventMsg::TurnStarted` – 回合开始的元数据，包括 `model_context_window` 和 `collaboration_mode_kind`
  - `EventMsg::TurnComplete` – 回合成功完成
  - `EventMsg::Error` – 回合因错误而停止
  - `EventMsg::Warning` – 客户端应向用户展示的非致命警告
  - `EventMsg::TurnComplete` – 包含一个 `response_id` 书签，指向该回合执行的最后一个 `response_id`。它可用于在之后的某个时间点继续该回合，也可以附带额外的用户输入。

### UserInput 条目

`Op::UserTurn` 的内容条目可以包括：

- `text` – 纯文本，以及可选的 UI 文本元素。
- `image` / `local_image` – 图片输入。
- `skill` – 显式选择 skill（`name`，以及指向 `SKILL.md` 的 `path`）。
- `mention` – 显式选择应用/连接器（`name`，以及 `app://{connector_id}` 形式的 `path`）。

注意：为兼容 v1 线上传输格式，`EventMsg::TurnStarted` 和 `EventMsg::TurnComplete` 会序列化为 `task_started` / `task_complete`。反序列化器同时接受 `task_*` 和 `turn_*` 标签。

每个回合返回的 `response_id` 与 API 的 `/responses` 端点中存储的 OpenAI `response_id` 一致。可以将其存储起来，并在将来的 `Sessions` 中用于恢复工作线程。

## 传输

可以运行在任何支持双向流式传输的传输方式之上。- 跨线程通道 - IPC 通道 - stdin/stdout - TCP - HTTP2 - gRPC

对于 stdin/stdout 和 TCP 等无分帧的传输方式，事件仍可干净地序列化为以换行符分隔的 JSON。除非某种特定传输方式拥有显式的适配器，否则应将提交载荷视为实现细节。

## 流程示例

常见交互的时序图示例。为简单起见，每张图中可能省略了一些不重要的事件。

### 基本 UI 流程

一次用户输入，随后是一个包含 2 个回合的任务

```mermaid
sequenceDiagram
    box UI
    participant user as 用户
    end
    box 守护进程
    participant codex as Codex
    participant session as Session
    participant task as Task
    end
    box Rest API
    participant agent as Model
    end
    user->>codex: Op::ConfigureSession
    codex-->>session: 创建会话
    codex->>user: Event::SessionConfigured
    user->>session: Op::UserTurn
    session-->>+task: 启动任务
    task->>user: Event::TurnStarted
    task->>agent: 提示词
    agent->>task: 响应 (exec)
    task->>-user: Event::ExecApprovalRequest
    user->>+task: Op::ExecApproval::Allow
    task->>user: Event::ExecStart
    task->>task: exec
    task->>user: Event::ExecStop
    task->>user: Event::TurnComplete
    task->>agent: stdout
    agent->>task: 响应 (patch)
    task->>task: 应用补丁 (自动批准)
    task->>agent: 成功
    agent->>task: 响应<br/>(msg + completed)
    task->>user: Event::AgentMessage
    task->>user: Event::TurnComplete
    task->>-user: Event::TurnComplete
```

### 任务中断

中断一个任务，并通过额外的用户输入继续。

```mermaid
sequenceDiagram
    box UI
    participant user as 用户
    end
    box 守护进程
    participant session as Session
    participant task1 as Task1
    participant task2 as Task2
    end
    box Rest API
    participant agent as Model
    end
    user->>session: Op::UserTurn
    session-->>+task1: 启动任务
    task1->>user: Event::TurnStarted
    task1->>agent: 提示词
    agent->>task1: 响应 (exec)
    task1->>task1: exec (自动批准)
    task1->>user: Event::TurnComplete
    task1->>agent: stdout
    task1->>agent: 响应 (exec)
    task1->>task1: exec (自动批准)
    user->>task1: Op::Interrupt
    task1->>-user: Event::Error("interrupted")
    user->>session: Op::UserTurn 附带响应书签
    session-->>+task2: 启动任务
    task2->>user: Event::TurnStarted
    task2->>agent: 提示词 + Task1 last_response_id
    agent->>task2: 响应 (exec)
    task2->>task2: exec (自动批准)
    task2->>user: Event::TurnComplete
    task2->>agent: stdout
    agent->>task2: msg + completed
    task2->>user: Event::AgentMessage
    task2->>user: Event::TurnComplete
    task2->>-user: Event::TurnComplete
```
