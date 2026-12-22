# Rollout 追踪

> **隐私：** rollout 追踪不是遥测。Codex **不会**上传或上报这些追踪；仅当设置了 `CODEX_ROLLOUT_TRACE_ROOT` 时，它才会写入本地追踪包。这些本地追踪包可能包含提示词、响应、工具输入/输出、终端输出和路径，因此请将其视为敏感数据。

Rollout 追踪是一条需主动启用的诊断路径，用于了解 Codex 会话期间发生了什么。它将原始运行时证据记录到磁盘上的本地追踪包中，然后将该追踪包回放为语义图，供调试器或 UI 检查。

**仅支持同一二进制文件回放**。必须由录制追踪包的那个 Codex 可执行文件来对其进行归约。发布版本或 schema 版本相同，并不能使另一个二进制文件兼容。原始事件日志和载荷格式是临时的实现细节，可能随写入器和归约器一同变化。

查看器和其他使用方读取 `state.json`，即归约后的追踪 API。它们可以使用 `manifest.json` 来发现和识别追踪包，例如按 `root_thread_id` 选择追踪。归约状态中的载荷引用让使用方能够检查原始证据。对 `state.json` schema 的每次更改都会提升 `REDUCED_TRACE_SCHEMA_VERSION`。请考虑对现有使用方的影响。允许破坏性变更。

关键的设计选择是：**先观察，后解释**。

热路径上的 Codex 代码不会在会话运行期间尝试构建最终的图。它写入有序的原始事件和载荷引用。随后由离线归约器判定哪些事件成为模型可见的对话、哪些事件属于运行时工作，以及信息如何在线程、工具、代码单元和终端会话之间流动。

## 它带来了什么

当普通的 transcript 不够用时，rollout 追踪使故障变得可调试。它们保留了足够的证据来回答以下问题：

- 哪个模型请求产生了这次工具调用？
- 这段输出来自模型可见的 transcript、code-mode 运行时值、终端操作，还是智能体通知？
- 哪个 code-mode `exec` 单元发起了某次嵌套工具调用？
- 哪个终端操作创建或复用了某个正在运行的进程？
- 哪个 multi-agent v2 工具调用派生了子线程、向其发送消息、从其接收消息或将其关闭？

归约后的 `state.json` 有意不只是一份 transcript。它是一张图，包含模型可见的对话，以及解释 Codex 如何走到这一步的运行时对象。

## 系统形态

```mermaid
flowchart TD
    subgraph Runtime["codex-core 运行时"]
        Protocol["协议生命周期\n线程开始/结束、回合开始/结束"]
        Inference["推理 + 压缩\n请求、响应、检查点"]
        Tools["工具分派\n模型直接调用的工具 + code-mode 嵌套工具"]
        CodeMode["code-mode 运行时\nexec 单元、让出、等待、终止"]
        Terminal["终端运行时\nexec_command / write_stdin 操作"]
        Agents["multi_agent_v2\n派生、任务投递、结果、关闭"]
    end

    Context["ThreadTraceContext\n支持空操作的根/子生产者"]
    Writer["TraceWriter\n分配 seq，并先于事件写入载荷"]

    subgraph Bundle["追踪包"]
        Manifest["manifest.json\ntrace_id、rollout_id、root_thread_id"]
        Events["trace.jsonl\n有序的原始事件主干"]
        Payloads["payloads/*.zst\n大型原始证据"]
    end

    Reducer["replay_bundle\n确定性离线归约器"]

    subgraph State["state.json"]
        Threads["线程 + 回合"]
        Conversation["conversation_items\n模型看到的内容"]
        RuntimeObjects["inference_calls、tool_calls、\ncode_cells、terminals、compactions"]
        Edges["interaction_edges\n派生、任务、结果、关闭"]
        RawRefs["raw_payload 引用"]
    end

    Protocol --> Context
    Inference --> Context
    Tools --> Context
    CodeMode --> Context
    Terminal --> Context
    Agents --> Context

    Context --> Writer
    Writer --> Manifest
    Writer --> Payloads
    Writer --> Events

    Manifest --> Reducer
    Events --> Reducer
    Payloads --> Reducer

    Reducer --> Threads
    Reducer --> Conversation
    Reducer --> RuntimeObjects
    Reducer --> Edges
    Reducer --> RawRefs
```

线程上下文有意保持精简，并支持空操作。根会话从 `CODEX_ROLLOUT_TRACE_ROOT` 启动一个上下文；新派生的子线程从父线程的上下文派生出自己的上下文，因此整棵 rollout 树共用一个写入器。被禁用的上下文接受相同的调用，但不记录任何内容。

启用追踪时，只有在线程的记录器成功初始化后，该线程才能启动或恢复。之后若写入失败，则停止记录。不完整的追踪包仍可用于回放。在关闭记录到达之前，归约后的 `recording_status` 为 `unclosed`。此后它会根据所引用的捕获内容变为 `complete` 或 `closed_with_partial_payloads`。

## 追踪包布局

一个追踪包包含：

- `manifest.json`：追踪标识和追踪包元数据。
- `trace.jsonl`：只追加的原始事件，按写入器分配的 `seq` 排序。
- `payloads/*.zst`：原始请求、响应、工具输入/结果、运行时事件、终端输出、压缩数据和协议快照。
- `state.json`：供使用方读取的归约后追踪，由 `codex debug trace-reduce` 写入。

Schema v3 在 `state.json` 的 `raw_payloads` 下为带编号的 Zstandard 分片建立索引。准备好的提示词共享完全相同的输入条目。在工具结果和工具运行时事件中，写入器可以共享任何 JSON 编码（包括引号和转义）至少为 64 KiB 的字符串值。每次出现都保留各自的父记录。在同一个追踪包内，编码后相同的值复用同一个子引用。写入器会先对完整的值计算哈希，再应用捕获限制。

例如，两个结果可能在互不相关的键下携带相同的大字符串：

```text
result A: {"preview": <large string>, "source": "raw_payload:7"}
result B: {"attachments": [<same large string>]}

A's literal fragments   {"preview":  |  , "source": "raw_payload:7"}
A's parts                           [child #7]
B's literal fragments   {"attachments": [  |  ]}
B's parts                                 [child #7]
```

只有记录器有序 `parts` 中的条目才是引用。读取器会在相邻片段之间插入每个子项的字节。一旦到达没有 parts 的记录，它就会原样返回该记录的字节。即使字面值 `"raw_payload:7"` 恰好与该追踪包中某个真实子项同名，它也会原样保留。

`PayloadReader::read` 会重建原始字节（包括空白和转义），或者报告捕获不完整。归约器也可以读取留存的 JSON，并借助单独的缺失槽位映射。这保留了字面 `null` 与被记录器省略的值之间的区别。被截断的记录带有原始长度和保留长度，可用 `read_prefix` 检查。

在 `config.toml` 中配置捕获限制。两个值均以字节为单位。

```toml
[rollout_trace]
max_payload_bytes = 67108864  # Default: 64 MiB per new body or separated value
max_bytes = 268435456         # Default: 256 MiB per bundle
```

追踪包预算涵盖 manifest、事件日志、布局和压缩后的载荷。会预留空间，供之后携带显式省略信息的事件使用。如果连一个事件都放不下，日志就在前一个完整事件处结束。可选的归约状态缓存单独生成。请使用录制追踪包的二进制文件对其进行归约。

对于一次推理调用，`raw_request_payload_id` 解析为发出的 HTTP 请求体或 WebSocket 消息，包括其 `previous_response_id` 和增量 `input`。`prepared_prompt_payload_id` 解析为 Core 进行格式化时的输入，包括基础指令及其来源、有序历史、工具和输出设置。如果延续自一次未被记录的 WebSocket 预热，开始事件还会链接完整的格式化输入，以便归约器补全缺失的历史。

每个追踪包由一个 worker 按提交顺序记录事件。对于推理开始事件，传输层共享其编码后的请求，Core 共享准备好的提示词。worker 会序列化提示词、压缩两个请求体，并在发布开始事件之前将其写入。远程压缩使用同一个 worker 对模型、指令、输入历史和并行工具调用设置进行快照。最多可有八个作业等待该 worker。使用 `TraceWriter::flush` 读取实时快照。关闭时会等待 worker 完成已接受的作业、封存分片并写入关闭标记。记录失败会阻止写入该标记。

写入器为分离出的内容值维护一个活动分片，为所有其他记录维护另一个活动分片。这样在某个值与其父布局之间交替时，两个压缩窗口都能保持打开。每个分片是一个 Zstandard 帧（级别 3、8 MiB 窗口、启用校验和）。每条记录依次包含小端 16 位 ID 长度、小端 64 位保留体长度、UTF-8 ID，以及保留的字节。写入器在发布记录的引用之前会先刷写该记录。每个流会在下一条记录将使未压缩大小超过 8 MiB 之前进行轮转。超大记录独占一个分片。在接近追踪包字节上限时，记录可以作为单独压缩的帧被接纳。即使两个当前帧都处于打开状态，也可以对实时追踪包进行归约。写入器会在发布 `RecordingCompleted` 之前封存这两个帧。

`trace_id` 标识这份诊断产物。`rollout_id` 标识所观察的 Codex rollout/会话。将两者分开，可以让我们在讨论所存储的追踪时，不与产品层面的会话标识相混淆。

运行录制时使用的可执行文件来归约其追踪包：

```bash
codex debug trace-reduce <trace-bundle>
```

默认情况下，这会写入 `<trace-bundle>/state.json`。在录制所用的二进制文件内，`codex_rollout_trace::replay_bundle` 会在内存中返回同样的归约图。

## 原始证据与归约图

```mermaid
flowchart LR
    Model["模型可见的载荷\n请求和响应输出条目"]
    Runtime["运行时观察\n工具分派、终端输出、code-mode JSON"]
    RawPayloads["payloads/*.zst\n确切证据"]
    Reducer["归约器"]
    Conversation["ConversationItem\n模型看到的内容"]
    ToolCall["ToolCall\n运行时工具边界"]
    CodeCell["CodeCell\n模型编写的 exec 单元"]
    TerminalOperation["TerminalOperation\n命令/写入/轮询"]
    InteractionEdge["InteractionEdge\n信息流"]

    Model --> RawPayloads
    Runtime --> RawPayloads
    RawPayloads --> Reducer

    Reducer --> Conversation
    Reducer --> ToolCall
    Reducer --> CodeCell
    Reducer --> TerminalOperation
    Reducer --> InteractionEdge

    CodeCell --> ToolCall
    ToolCall --> TerminalOperation
    ToolCall --> InteractionEdge
    Conversation --> InteractionEdge
```

正是由于这种区别，该模型才同时具有原始载荷引用和语义对象。例如，code-mode 嵌套工具调用在 JavaScript 运行时边界上有 JSON 输入和输出，但模型可见的 transcript 只包含外层的 `exec` 自定义工具调用及其最终输出。

归约器将这些事实分开保存：

- `ConversationItem` 记录出现在面向模型的请求/响应中的内容。
- `ToolCall`、`CodeCell`、`TerminalOperation`、`InferenceCall` 和 `Compaction` 记录运行时/调试边界。
- `InteractionEdge` 记录对象之间的信息流，例如 `spawn_agent` 工具调用将任务投递到子线程。
- 当查看器需要比归约图内联存储更多的细节时，`RawPayloadRef` 会指回确切的证据。

## Multi-Agent v2

Multi-agent v2 的子线程共用根追踪写入器。这意味着一个根追踪包会归约为一张图，其中包含父线程、子线程以及它们之间的边。

```mermaid
flowchart LR
    RootTool["根 ToolCall\nspawn_agent / followup_task / send_message"]
    ChildInput["子 ConversationItem\n注入的任务/消息"]
    ChildThread["子 AgentThread"]
    ChildResult["子助手 ConversationItem\n结果消息"]
    RootNotice["根 ConversationItem\n子智能体通知"]
    CloseTool["根 ToolCall\nclose_agent"]
    TargetThread["目标 AgentThread"]

    RootTool -- "派生/任务边" --> ChildInput
    ChildInput --> ChildThread
    ChildThread --> ChildResult
    ChildResult -- "agent_result 边" --> RootNotice
    CloseTool -- "close_agent 边" --> TargetThread
```

顶层的独立线程仍各自拥有独立的追踪包。派生的子线程则不同：它们属于同一棵 rollout 树，因此应归入同一份原始事件日志、载荷目录和归约后的 `state.json`。

## 归约器不变量

在原始证据应当自洽的地方，归约器会严格要求：

- 原始事件按 `seq` 顺序回放；
- 载荷记录必须在事件引用它们之前就可读取；
- 归约后的对象 ID 在一次回放内保持稳定；
- 运行时事件可以排队等待，直到观察到模型可见的来源或投递目标；
- 模型可见的对话源自面向模型的载荷，而不是源自运行时的便利输出；
- 运行时载荷是证据，但不能证明模型看到了相同的字节。

这些不变量使归约图能够保持精简，同时在调试器需要解释某个对象或边为何存在时，保留一条回到原始证据的路径。
