# Codex 云端客户端

可复用的 Rust 客户端，用于基于 HTTP/2 的原生 ThreadService gRPC，不依赖 TUI、常规 app-server 或私有 monorepo。当前切片支持 `Resume` 和实时 `Attach`。它不使用 HTTP `/grpc` JSON 网关。

调用方提供受信任的原生 gRPC 源（scheme/host/port，不含路径）、ChatGPT bearer token、所选账户 ID 以及已配置的 `HttpClientFactory`。必须使用 HTTPS，唯一的例外是使用不受限、非托管的 factory 直接访问回环地址的 HTTP。该例外会绕过代理，以便明文凭据只留在本地。对于 HTTPS，由共享 HTTP 客户端处理代理、自定义 CA 和网络策略；重定向会被拒绝。Tonic 负责 gRPC 分帧、protobuf 编码、消息大小上限（64 MiB）以及状态/trailer 处理。请在加载凭据之前绑定 factory 策略；登录或账户变更时需重新构建。

`ResumeRequest.wait = false` 确认的是已受理，而不是已就绪。超时或断开连接后，工作可能仍处于已受理状态，因此本 crate 绝不重试变更操作或 Resume。如果格式错误的 gRPC 状态导致连接池退役，`ReadThread`、`ListThreads`、`ListTurns`、`ListItems` 和初始 `Attach` 建立会在原截止时间内重试一次。`Attach` 会检查已缓冲的 trailer，而不等待第一个事件。一旦 `attach()` 返回，即使流仍没有动静，调用方也可以发送消息。之后出现的错误会结束该流，以便调用方重新连接并重新加载历史。新的 `Attach` 只传递实时事件，可能会错过回合的完成事件。丢弃该流会分离，但不会停止线程，也不会应答审批。Resume 和 Attach 建立的本地截止时间为 150 秒；实时流没有空闲截止时间。建立过程不会发送 gRPC 截止时间，以免健康的流因此过期。

`Event::Transcript` 解码选定的文本、命令输出、补丁和回合更新。它会校验线程 ID 并公开解码后的字段。服务器提供时，回合更新会包含开始时间、完成时间和持续时长。其他通知和服务器请求仍为不透明的 protobuf 载荷，并保留未知字段。它们不是 ProtoJSON，也不是 app-server JSON-RPC。原生状态码、消息和二进制详情可以显式获取；凭据、事件和错误诊断信息会被脱敏。条目生命周期更新会报告受支持的消息、命令和文件更改摘要。智能体消息摘要会保留结构化问题，即使其文本为空。不受支持的条目种类保持不透明。审批回复和重新连接属于后续切片。`wire.rs` 中的最小信封和 `ResumeRequest` 与 ThreadService 的字段编号一致；构建本 crate 不需要检出 monorepo，也不需要 protobuf 编译器。

通过环境提供 `CODEX_CLOUD_ACCESS_TOKEN` 和 `CODEX_CLOUD_ACCOUNT_ID`，然后在 `codex-rs` 中运行这个独立的消费者程序：

```sh
cargo run -p codex-cloud-client --example attach -- "$CODEX_CLOUD_GRPC_ENDPOINT" "$CODEX_CLOUD_THREAD_ID"
```

请使用已有的、已授权的线程和原生 gRPC 源。不会假定任何生产 URL。公开的原生入口是一项推出假设，并未由夹具测试证明。本次改动不会将包发布到 registry。

历史读取使用原生的 `ListTurns`（已存储的回合元数据）和 `ListItems`（单个回合或整个线程）。调用返回一页结果，附带向前/向后的不透明游标，保持服务器顺序，并保留原始响应和行。复用游标时，账户、线程和过滤条件必须相同。使用 `next_cursor` 时保持排序顺序，使用 `backwards_cursor` 时则将其反转。调用绝不会自动翻页。变体或命令来源未知的条目会保留在页中，但没有类型化摘要。

历史页与 Attach 之间没有共享的修订版本或重放游标。一页结果并不是历史/实时之间的原子边界，时间戳也不是事件偏移量。不要把缓冲的增量追加到已获取的快照上：快照可能已经包含该文本。完整的条目快照可以替换账户/宿主/线程/回合/条目标识都匹配的内容；它们不得产生重复的 transcript 行。断开连接、无类型的恢复通知以及不确定的重叠，都需要重新加载权威历史。本 crate 公开读取原语；在宣称无损恢复或实时/历史对账之前，仍需要一个协调的重新同步/显示状态机。

`add_user_message` 使用线程的现有配置提交有序的文本和图像部分。使用 `UserMessageInput::Text`，或使用带有 `ImageReference::Url`（仅限内联 data URL）或 `ImageReference::FileId` 以及可选 `ImageDetail` 的 `UserMessageInput::Image`。支持仅含图像的输入；本地路径必须由调用方在提交前转换。URL 前缀不区分大小写，且必须包含非空数据；HTTP 图像 URL 会在本地被拒绝，因为后端会将其忽略。文件 ID 不得为空白。包含图像的请求，其编码后信封的上限为 3.75 MiB，即在 CCA 的 4 MiB 转发限制之下预留 256 KiB。纯文本保留 64 MiB 的编码消息限制。文本部分通过 `UserMessageTextElement` 携带可选的 UTF-8 字节区间；空的区间列表会保持纯文本的线上编码。对于文本和图像回显，用户消息摘要都会保留有序内容和客户端 ID。

请显式选择 `StartIfIdle`、`Steer` 或 `Queue`；受理结果会区分已启动、已引导、重复和已排队。请为每个逻辑输入持久化一个唯一的客户端消息 ID，并在对不确定的提交进行对账时保持不变。成功意味着已受理，而不是已完成。`interrupt_turn` 针对单个线程/回合，不会停止线程，也不会删除已排队的输入。重复受理只在提供了原始回合 ID 时公开该 ID。其线上回合状态由后端合成，不描述当前的生命周期状态；请重新加载历史或观察 Attach，而不要把该回执当作活动回合。

`MutationError::InvalidRequest` 表示本地校验在发送前拒绝了请求。`OutcomeUnknown` 保留源错误：即使是服务器错误也可能发生在受理之后，因此仅凭状态码不能证明请求被拒绝。格式错误的成功回复和不匹配的响应 ID 同样属于不确定结果。不会执行自动重试；丢弃待处理的调用不会撤销远程工作。在决定再次尝试是否安全之前，请先与服务器状态对账。其他输入种类、配置覆盖和自动结果对账尚未实现。

attach 示例接受两个可选的附加参数，用于在附加后显式发送一条消息：持久化的客户端消息 ID 和文本。它使用 `StartIfIdle`，在受理期间排空事件，并且只打印脱敏后的事件种类：

```sh
cargo run -p codex-cloud-client --example attach -- "$CODEX_CLOUD_GRPC_ENDPOINT" "$CODEX_CLOUD_THREAD_ID" "$CODEX_CLOUD_MESSAGE_ID" 'Explain this project'
```

`prewarm_default_thread` 在默认的托管云环境中准备一个普通编码线程，可选择指定模型/提供方。它返回原生线程标识和解析后的设置，无需单独的激活 RPC。服务会在受理第一条用户消息时使该线程可被发现。执行器选择和路径由服务负责；调用方不提供本地 cwd、工作区根目录、自定义配置或 Aeon 模式。此 API 不会请求临时线程。Prewarm 只发送一次；超时、断开连接或格式错误的响应，都可能留下一个已准备好、但调用方未收到其标识的线程。重试和清理都不会自动进行。
