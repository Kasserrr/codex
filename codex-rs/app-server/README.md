# 受管的人工命令检查点

受管 `requirements.toml` 中带有 `decision = "prompt-user"` 的前缀规则，在交互式 Codex CLI 中已是稳定功能。匹配的命令在运行前必须由人重新做出决定，启用自动审查时也不例外。会话级审批和持久审批都不能满足该检查点。规则遵循常规的命令前缀匹配语义，包括精确路径优先和可执行文件映射。

## App-server 集成（实验性）

支持此工作流的 app-server 客户端在初始化时必须带上 `experimentalApi: true` 和 `requiredHumanApproval: true`。

服务器会发送 `item/commandExecution/requestApproval`，其中包含 `kind: "humanCommand"`、唯一的 `approvalId` 以及要展示的命令。只有 `accept`、`decline` 和 `cancel` 是有效响应。只有具备该能力的客户端才能接收或应答这些请求。具备该能力的客户端重新连接时，待处理的提示走常规的审批重放流程。如果请求审批时没有具备该能力的连接，命令会被拒绝。获批的命令启动后，由常规的命令执行事件报告其执行条目。

# 创建唯一目录（实验性）

`fs/createUniqueDirectory` 会创建缺失的上级目录，在首选的绝对路径 `path` 处占用一个全新的目录，并可选择创建直接子目录。

```json
{
  "path": "/srv/runs/batch/report",
  "resolveSymlinksThrough": "/srv/runs",
  "subdirectories": ["data", "logs"]
}
```

服务器依次以独占方式尝试创建 `report`、`report-2` 至 `report-100`，然后最多再尝试五个 UUID 后缀。首选名称最长为 218 个 UTF-8 字节，以便为后缀留出空间。

默认情况下，服务器遍历路径时不跟随符号链接。`resolveSymlinksThrough` 允许在 `path` 的某个受信任绝对上级目录及其之前的路径中使用符号链接，包括该上级目录本身。在示例中，`/srv/runs` 可以是符号链接。在其物理路径之下的每个操作，包括创建 `batch`、`report`、`data` 和 `logs`，都采用不跟随符号链接的遍历方式。只要任一输入包含 `..` 路径成分，服务器就会在创建任何内容之前拒绝请求。

`subdirectories` 最多接受 16 个互不相同的名称，每个最长 255 字节。结果包含所分配的绝对路径 `path` 和 `subdirectoriesCreated`。如果请求的子目录全部创建成功（包括列表为空的情况），后者为 true。只要有子目录创建失败，结果即为 false，服务器会保留该目录以及所有已成功创建的子目录。

名称占用是原子操作。子目录的创建和验证各自使用一次全新的路径查找，因此外部重命名可能在两次操作之间替换掉真实目录。响应丢失后重试，可能会创建第二个目录。当宿主明确以未知方法为由拒绝该方法时，客户端可以回退。如果错误中的 `data.directoryClaimAttempted` 为 `false`，同样可以确认服务器从未尝试占用名称，但它可能已创建了上级目录。在这种情况下，客户端只要保留必需的路径检查就可以重试。较旧的服务器会省略此字段；字段缺失时，无法对占用情况作任何保证。

# 重新加入正在运行的线程

`thread/resume` 成功后，对于当前回合中未包含在响应里的每个未完成条目，app-server 会向重新连接的客户端发送一条 `item/started`。这些通知先于新的实时事件到达，并包含已流式传输的助手文本，以及命令输出的最近 20,000 个字符。

重放是尽力而为的。如果某条命令在其回合结束后仍在运行，你可能会收到它的输出或 `item/completed`，而此前并未看到 `item/started`。

# 线程记忆摘要（实验性）

`thread/memory/read` 针对已加载的线程接受 `{threadId}`，并返回 `{summary}`。请先启动或恢复该线程。摘要使用该线程解析得到的记忆版本，包括线程专属的配置覆盖。当记忆功能被禁用，或所选摘要缺失、不可读或为空白时，它为 `null`。它绝不会回退到另一个记忆版本。

# 回合摘要中的已投递提示词

将 `turn/start.toolOutput.kind` 设为 `delegation` 表示来自另一个线程的提示词，设为 `automation` 表示定时提示词，设为 `toolResult` 表示普通结果。对应的 `functionCallOutput` 历史条目带有相同的 kind。省略 `kind` 或传入 `null` 会保留旧版检测方式。

委派和自动化要求 `toolOutput.output` 为字符串。对这两者，`turn/start` 都会拒绝内容数组，即使其中只包含 `input_text` 条目。普通工具结果仍可包含数组和媒体。要发送带图片的用户提示词，请使用 `turn/start.input`。

当这两类提示词的文本非空白，且其前面只有上下文压缩时，它们都可以作为回合摘要的开头。当某次投递用于引导（steer）活动回合时，服务器会在历史条目上设置 `isSteer: true`。引导消息会保留其 kind，且不能作为摘要的开头。这两个字段都不会改变模型的输入或该输出的权限效力。

线程预览和 TUI 会显示委派的提示词，以及 Desktop cron 和 heartbeat 运行中的指令。TUI 将这些运行标注为“Sent by scheduled task”。两处界面都会跳过空的或无法识别的自动化提示词，以免显示调度元数据。历史记录和回合摘要则保留原始输出。

# 线程元数据分页（实验性）

使用 `experimentalApi: true` 的客户端可以在请求 `thread/turns/list` 时带上 `itemsView: "summary"`，以获取本地分页历史中已完成回合的精简事实。每个回合的 `metadata` 包含 `data` 和 `nextCursor`。空数组加 null 游标表示工作进程没有发现任何事实。`metadata` 为 null 则表示客户端需要原始条目才能获得完整覆盖。

工作进程在条目保存时提取事实，并且只有在观察到整个回合直至其完成之后才会公开这些事实。如果漏掉更新或在回合中途重启，该回合就仍走完整条目路径。已完成回合的已保存结果在重启后依然有效。工作进程绝不会回填已建立索引的历史，并且在检测到 NFS 存储时保持禁用。

两个 API 读取的投影历史与回合列表相同。如果后续编辑已写入 rollout 文件但尚未出现在历史中，客户端仍可能看到较早的元数据。一旦历史包含了该编辑，该回合就需要使用其原始条目。

每个条目包含 `turnId`、可为 null 的 `sourceItemId`、`firstSeenOrdinal` 和带类型的 `record`。一个条目可能产生跨越多页的多个记录。如需详情，请用源条目 ID 调用 `thread/items/read`。

新的 `steerInlineImage` 和 `generatedImage` 记录可以包含 `imageRef`，其坐标和可选尺寸与延迟加载的历史条目相同。将其坐标和线程 ID 传给 `thread/images/read` 即可获取原始像素。较旧的记录没有该引用，仍可能需要读取条目。请求选项 `deferImages` 控制摘要条目中的图片。元数据记录绝不会包含内联图片像素。

一条 `fileEdits` 记录包含单个补丁的有序路径，以及此前命令的工作目录。只有文件的最后一次出现才带有其净增和净删行数。完全还原时，两个计数均为 null。计数缺失或存在歧义，以及记录大于其来源时，需要使用原始回合条目。

## 列出记录与继续读取摘要

调用 `thread/metadata/list` 并传入 `threadId`，可按从新到旧的顺序分页浏览回合，每个回合内按来源顺序排列。传入 `turnId` 可限定列表范围。要继续读取内嵌页，请传入其回合 ID，并将 `nextCursor` 作为 `cursor` 传入。各次请求之间应保持相同的范围。要查看新回合以及已翻过位置上的变更，请刷新。

每个响应包含 `data`、`nextCursor` 和 `unavailableTurnIds`。请跨页收集这些 ID，以确定哪些回合需要完整条目，包括活动回合。即使遇到空页，也要继续跟随 `nextCursor`。该方法要求使用本地分页历史，对于等待迁移的线程会返回不支持的操作错误。

每个内嵌页最多包含 16 条记录。独立的列表页最多扫描 16 个回合，并最多返回 `limit` 条记录（默认值和最大值均为 128）。单条记录可能很大，因此响应的字节大小会有所不同。

# 按账号划分的本地历史

在 `thread/list` 或 `thread/search` 上传入 `currentAccountOnly: true`，可将本地发现范围限定为当前 ChatGPT 登录。新创建的线程会记录其发现范围按账号限定，且所记录的每个创建者用户 ID 或账号 ID 都必须匹配。在此变更之前创建的线程以及没有创建者 ID 的线程，在切换账号后仍然可见。恢复和还原会保留这一区别；分叉则是新线程。限定范围的请求会跳过 rollout 头部无法读取的候选项。使用 API 密钥登录时可以看到全部本地历史。通过线程 ID 直接访问仍然可用。

# 流式线程搜索（实验性）

`thread/search` 仍返回单个分页响应。以 `experimentalApi: true` 初始化的客户端可以改为调用 `thread/search/stream`，参数相同（去除首尾空白后的搜索词最多 65,536 个 UTF-8 字节）。它会尽力发出 `thread/search/partial` 通知，其中包含原始 `requestId` 和一小部分已验证的结果。部分结果可能被丢弃，可能不在最终页内，并且使用已存储的线程元数据；请用最终响应替换它们，结果、排序和游标均以最终响应为准。

要取消原始流式请求，请在同一连接上发送 `thread/search/stream/cancel` 并附带 `{requestId}`。客户端可以使用 UUID 字符串作为搜索请求 ID。取消 RPC 有自己的 ID，并返回 `{}`；搜索会独立完成：若取消抢先生效，则以错误结束；若完成与取消发生竞争，则可能成功。未知或已结束的 ID 为空操作。`thread/search/cancel` 只针对现有的非流式方法。JavaScript 客户端可以把 `AbortSignal` 监听器连接到相应的取消 RPC。

# 线程列表 ID 过滤器

`thread/list` 接受 `includedThreadIds` 以列出特定的已保存线程，并接受 `excludedThreadIds` 以排除它们。两者各自最多接受 100 个线程 ID 字符串。省略某个数组或发送 null，表示该过滤器不作限制。空的包含列表不匹配任何内容；空的排除列表不移除任何内容。任一数组中存在无效 ID 或超过 100 个条目时，返回 JSON-RPC 错误 `-32602`。重复项计入各自的上限。

两个 ID 过滤器都会在分页之前与其他列表过滤器（包括 `currentAccountOnly`）一起应用。每页会填充到请求的上限（最多 100），或直到匹配项耗尽。当某个 ID 同时出现在两个数组中时，以排除为准。每次使用游标时都要发送相同的过滤器。匹配项的顺序由常规列表排序决定。只要存在包含数组，本地存储就会使用已建立索引的元数据，即使 `useStateDbOnly` 为 false。索引中不存在的 ID 不产生匹配。较旧的 App Server 会忽略 `includedThreadIds`。需要核对已保存 ID 的客户端必须先确认服务器支持该功能，才能将缺失的匹配视为已移除。

当本地状态数据库无法处理查询时，仅数据库请求（`useStateDbOnly: true`）会返回 JSON-RPC 错误 `-32603`，即使 cwd 过滤器为空也是如此。如果存储在填充页面时重复返回同一游标，列表操作也会返回 `-32603`。这些错误并不能证明历史已耗尽；调用方可以重试。带有 `nextCursor: null` 的成功响应仍表示已耗尽。默认的扫描并修复请求保留其文件系统回退。

# 线程分区移动

`thread/section/move` 成功后，app-server 会向其已连接的客户端广播 `thread/section/changed`。该通知携带 `threadId` 和目标 `sectionId`，移除时后者为 null。在分区内部移动同样会发出此事件，以便客户端刷新其顺序。

# 关闭期间的准入错误

当优雅关闭过程拒绝新工作时，app-server 返回 JSON-RPC 错误 `-32600`，并附带 `data: {"reason":"serverShuttingDown"}`。客户端可以利用该 reason 将关闭与其他无效请求区分开来。

# 线程已读状态（实验性）

本地持久化的用户线程和智能体创建的聊天（`agent_created_thread`）会在 `thread/read` 响应中公开 `readState`。`thread/list` 返回 `readStates`，即从所返回页面上符合条件的线程 ID 到其回执的映射。该值为 null（或在较旧的服务器上缺失）表示持久已读状态不可用；映射中缺少某个条目表示该行不符合条件。临时线程、尚未持久化的线程、服务线程以及其他由产品拥有的线程均不符合条件。共享的 `Thread` 对象（包括搜索和生命周期响应中的）不携带回执。在启动、恢复或分叉之后，请使用 `thread/read` 获取当前回执。每个本地线程有一个回执，其存储归属与线程相同。

已读状态的形式为 `{firstUnread, revision}`。`firstUnread` 在已读时为 null；对于显式的未读标记（即使是空线程）为 `{type:"threadStart"}`；对于最早的符合条件的已完成结果则为 `{type:"turn", turnId}`。`revision` 是不透明字符串，作用域限于此线程。

只有新投递的、持久的、可见的终态结果才会推进已读状态，且发生在 `turn/completed` 之前。每个新结果都会改变修订版本，即使较早的回合仍是第一个未读位置。还原分页线程会清除被移除的位置；显式的线程起点标记会保留。加载快照绝不会确认活动；空线程起始为已读，分叉的历史不会将继承的回合作为新结果发布。

启用 `initialize.capabilities.experimentalApi` 后，即可更新已读状态并接收其通知。

`thread/readState/update` 接受 `{threadId, expectedRevision, operation}`，其中 operation 为 `{type:"read"}` 或 `{type:"unread"}`。请使用实际看到的行或对话记录的修订版本。未读编辑从 `threadStart` 开始；已读编辑会清除该位置。两者都要求修订版本精确匹配，两种冲突都会返回 `-32600`，并以 `{reason:"readStateConflict", readState:<current>}` 作为错误数据。不要盲目重试：原始操作可能早于某个未看到的结果或另一个窗口的标记。不可用的线程会失败；写入绝不会改变最近活动时间。

每当持久回执发生变化时，服务器都会向已初始化的实验性客户端广播 `thread/readState/changed`，包括它们尚未打开的聊天。客户端可以忽略无关的线程 ID，或通过 `optOutNotificationMethods` 屏蔽该方法。修订版本是相等性令牌，不是时钟：绝不要跨线程或跨宿主比较或合并它们。当并发响应不一致时，请用 `thread/read` 刷新。重新连接后请刷新列表，以补上断开期间错过的变更。

# 延迟加载图片（实验性）

启用 `experimentalApi` 的客户端可以在 `thread/items/list`、`thread/items/read` 或分页的 `thread/turns/list` 摘要上设置 `deferImages: true`。`imageRef` 可以替代内联的 `url` 或 `result`。在 NFS 上，图片保持内联。省略该标志或发送 `false` 会保留通常的内联响应。文件 ID、远程 URL 和本地路径保持不变。

例如，内容索引 1 处的用户图片可以表示为

```json
{
  "type": "image",
  "imageRef": {
    "turnId": "T1",
    "itemId": "I1",
    "index": 1,
    "width": 384,
    "height": 256,
    "sourceKey": "M1:0"
  }
}
```

存在 `width` 和 `height` 时，可用它们为图片预留空间。读取用的 `index` 会计入所有内容条目。对于上传的图片，`sourceKey` 由 `clientUserMessageId` 和从零开始的图片位置组合而成，该位置计入文件 ID、远程 URL 和本地图片。此处 `M1:0` 标识消息 `M1` 中的第一张图片。生成的图片以及没有客户端 ID 的消息，其键为 null。

缓存未命中时，请调用 `thread/images/read`，传入线程 ID、`turnId`、`itemId`、`index`，以及存在时的 `sourceKey`。对于上传的图片，它返回原始 `url`；对于生成的图片（索引 0），它返回 `result`。

# Guardian 熔断错误

设置 `auto_review.circuit_break_action = "strict"` 后，当 Guardian 达到其拒绝上限时，`TurnAborted.error` 中会包含 `TooManyDenials`。App-server 在通知和历史中将其公开为 `turn.error.codexErrorInfo = "tooManyDenials"`。

默认值 `"default"` 不设置此错误。两种模式都保留警告、拒绝上限和中断状态；两者都不会单独发出 `Error` 事件。

# 模型目录的提供方要求

`modelProvider/default/set` 为新线程和未限定范围的模型列表选择一个已配置的提供方。发送 `{"providerId": "my_gateway"}`。响应使用与其他配置写入相同的 `ConfigWriteResponse`。有效的选择会在下次读取时刷新目录。通过 `modelProvider/config/write` 编辑活动提供方同样会刷新该快照。

省略 `modelProvider` 时，`model/list` 使用当前默认值。对于在默认值变更后仍保留其原提供方的聊天，可传入提供方 ID 来列出模型。未知的选择器会返回 JSON-RPC 错误 `-32600`，并附带 `data.type = "modelProviderNotConfigured"` 和所请求的 `modelProvider`。

`model/list` 会检查其所选提供方是否符合当前的受管提供方要求，模型目录的定期刷新则会对当前默认提供方做同样的检查。如果该提供方不再合规，`model/list` 会返回 JSON-RPC 错误 `-32600`，要求客户端重启 Codex，而后台刷新会跳过旧端点。要求加载失败也会阻止这些操作。即使目录已缓存，检查仍然适用。

# MCP 任务进度

当回合正在等待某个 MCP 任务时，`item/mcpToolCall/progress` 携带最新的 `message`。请将其 `threadId`、`turnId` 和 `itemId` 与 `item/started` 中的线程、回合和 `item.id` 对应起来，并就地更新该条目的状态。Codex 会跳过重复的状态消息。当条目的结果在 `item/completed` 中到达时，清除其进度。收到 `turn/completed` 时，清除该回合所有剩余的进度。被中断的回合可能在 MCP 调用发出 `item/completed` 之前就结束。

# MCP App UI

`mcpToolCall.mcpAppUi` 记录被调用描述符的 `resourceUri` 和显式的 `preferredModelDisplayMode`（`inline` 或 `fullscreen`）。偏好缺失或不受支持时，`mcpAppUi` 不设置；`mcpAppResourceUri` 会保留该 URI，以便客户端应用资源的默认显示方式。UI 信息会保留在工具调用事件和已保存的历史中，因此客户端无需等待完整的 MCP 目录即可渲染。

对于较旧的历史，以及只在结果元数据中声明小组件的工具，该字段为 null；对于这些调用，客户端保留目录发现方式。现有的资源 URI 字段仍可供较旧的客户端使用。

客户端可以在 `mcpServer/resource/read` 上传入可选的 `_meta` 对象。app server 会将其中的条目转发给 MCP `resources/read`，包括绑定到发起工具调用的读取。在每个 MCP 服务器上，键 `x-codex-turn-metadata`、`threadId` 和 `codex/connectionLease` 都保留给宿主上下文。对 `codex_apps` 的读取还额外保留 `connector_id`、`link_id` 以及嵌套的 `_codex_apps.resource_uri` 字段，用于托管应用路由。如果请求的 `_meta` 中包含保留字段，则会在发送 MCP 读取之前被拒绝。

# 初始 Daybreak 选择（实验性）

在启用 `experimentalApi` 的情况下，持久线程可在 `thread/start` 上接受 `daybreakEnabled`。响应和 `thread/started` 通知都会在 `thread.daybreakEnabled` 中包含初始选择。该选择与线程的其他初始元数据一起暂存，并在线程持久化时保存。未使用过的线程不保证能在重启后保留。省略或传 null 则不设置该选择。临时线程无法保存它。后续变更请使用 `thread/metadata/update`。此偏好不会选择 `turn/start.cyberAccessProgram`，也不会授予对访问计划的访问权限。

启用 `daybreak_program_propagation` 后，自动目标回合会使用线程当前的 `daybreakEnabled` 设置，重启后也是如此。如果模型要求 Daybreak，该回合会使用它，但不改变线程设置。否则，当该设置未设定时，由服务器选择计划。原生子智能体从派生它的回合继承该选择，并针对自己的模型进行解析。原始回合的 `cyberAccessProgram` 不会延续到之后的目标回合。

对于较旧的实验性客户端，`thread.daybreakProgramPropagationEnrolled` 报告实时会话启动时是否启用了传播。仅有已存储的元数据时，结果为 null。服务器会忽略 `thread/start` 上的此字段，包括较旧客户端发送 `false` 的情况。

# 应用网络策略

App-server 在启动时以及现有的显式配置/账号重新加载时加载应用网络策略。对本地要求文件的编辑在下次显式重新加载或重启时生效。安装新策略会取消其不再允许的请求；策略加载失败会阻止网络流量。

嵌入式 app-server 会为其构建的客户端安装相同的策略感知要求加载器。嵌入它的 TUI 和 exec 运行时会在创建遥测提供方、后台 HTTP 客户端和执行器连接之前安装同一策略。TUI worktree 云加载器在重新加载时保留该共享策略。

<a id="user-verification-cancellation-experimental"></a>

# 取消用户验证（实验性）

本地 UI 客户端可以在启用 `experimentalApi` 的情况下发送 `userVerification/cancel` 并附带 `{requestId}`，以取消原生用户验证 RPC。结果是空的确认（`{}`）。此 API 不会启用桌面端验证能力的通告。

`requestId` 是同一连接上原始 status、enroll、delete 或 verify RPC 的字符串或整数 ID，而不是服务器征询 ID。每个操作都应使用新的 ID，取消 RPC 也应使用不同的 ID。未知、已结束、无关以及来自其他连接的请求均为空操作。

该确认表示取消信号已发出，并不等待操作系统提示关闭。原始 RPC 独立完成；当取消阻止其完成时，结果为 `cancelled/interrupted`。取消无法回滚已完成的效果。在证明等待出站队列容量期间，取消仍然有效，但无法撤回已入队的响应。

`biometricType` 在已知时报告该次成功签名所用的原生方法。对于受 Touch ID 保护的成功签名操作，它为 `"fingerprint"`；未知时为 `null`。较旧的服务器会省略它。它只是上下文信息，不是额外的已签名证明字段。

取消或解决某个征询本身并不会停止单独的 `userVerification/verify` RPC。客户端必须单独取消该 RPC，并丢弃在审批被取消或解决之后才到达的证明。每个 app-server 只运行一个原生工作进程；如果操作系统调用在取消或超时后仍处于活动状态，后续本地操作会返回 `failed/providerError`，直到该工作进程退出。

# 托管 Codex Apps MCP 协议

在 app-server 和独立 Codex 中，宿主拥有的 HTTP `codex_apps` 服务器默认使用 Legacy。要发现 2026-07-28 协议，请在 `[features]` 下设置 `codex_apps_mcp_2026_07_28 = true`，或通过 `experimentalFeature/enablement/set` 发送值为 true 的运行时覆盖。当服务器不支持该协议时，发现过程会回退到 Legacy。显式配置优先。该专用设置不适用于第三方 HTTP 服务器或本地 `codex_app` stdio 服务器。现有的 `mcp_2026_07_28` 标志仍然管控其他符合条件的服务器，无论其名称或 URL 是否与托管 Apps 相似。App-server 不会持久化此选择。

## 托管资源读取

`mcpServer/resource/read` 接受 `target: {connectorId, linkId}`，用于在不进行工具发现的情况下直接读取托管应用。Core 会将非空白的 `linkId` 原样转发，由 Plugin Service 进行授权。只有显式的 `null` 才会请求无身份验证访问，并受后端策略约束。

当运行时必须验证发起打开的调用时，请将 `originCallId` 与 `threadId` 一起使用。它优先于调用方的路由提示。运行时会检查 URI、当前操作和账号，然后将经过验证的应用和链接作为直接目标发送。如果发起打开的调用没有链接，发现范围仍限于该应用。

对于没有发起调用的发现，`connectorId` 会将读取限制在该应用内。

# 项目信任

如果配置发现过程在某个目录中找不到项目根标记、Git 检出或项目本地的 `.codex` 目录，`thread/start` 就不会为该目录持久化项目信任。在那里启动任务不会预先批准之后添加的项目配置。项目现有的信任决定和权限检查保持不变。

启用 `experimentalApi` 的客户端可以在 `thread/start` 上设置 `disableImplicitProjectTrust: true`。如果有效权限会隐式授予项目信任，服务器会在授予信任或创建线程之前拒绝该请求。省略该字段或将其设为 `false` 会保留正常行为。

例如，在用户输入时预先准备线程的客户端，可以等到提交时再去掉该标志，重试被拒绝的启动。请先确认服务器支持该功能，因为较旧的服务器可能会忽略此字段。被接受的启动会按所请求的 `sessionStartSource` 使用常规的权限、指令和 hook。未使用过的线程仍可运行 `SessionEnd` hook。

## 隔离的动态工具（实验性）

要获得全新的审查者，请发送 `thread/start`，带上 `isolatedDynamicTools: true`、`ephemeral: true`、`environments: []`、显式的 `baseInstructions` 和 `developerInstructions`，并且 `dynamicTools` 中只包含独立函数。请省略能力根。已配置的提示词文件必须能正常加载，但其内容和本地指令不会进入线程的模型上下文。它不会授予项目信任。如果本地设置禁用了受管 hook，或某个必需的 hook 无法运行，启动就会失败。

线程在其整个生命周期内保留其工具和受管 hook。每次审查都应启动全新的线程，以便其获取受管 hook 的变更。在通过 `turn/start` 发送证据之前，请等待响应中出现 `isolatedDynamicTools: true`。这些线程会拒绝 `review/start`，因为它会启动一个委派。它们也会拒绝 `thread/resume`，包括指向该实时线程的 rollout 路径。较旧的服务器可能会忽略该请求字段。

# 审查交付

`review/start` 在所提供的线程上运行审查，并返回相同的 `reviewThreadId`。客户端可以省略 `delivery`、发送 `null` 或指定 `"inline"`。曾使用 `"detached"` 的客户端应调用 `thread/start`，并将新的线程 ID 传给 `review/start`。要在使用自定义审查指令的同时保留原始对话历史，请先使用 `thread/fork`，再使用 `turn/start`。

## 对已录制内容的 Guardian 审查（实验性）

在空闲线程上，`thread/guardianReview` 会评估所提供的 `toolCall`，既不追加也不执行它。

如果 app-server 启动时 `features.guardianv3.enabled = true`，请使用 `thread/start` 并带上 `ephemeral: false` 和 `historyMode: "paginated"` 创建全新的根线程。用 `thread/inject_items` 注入历史，然后调用 `thread/guardianReview` 并传入 `threadId` 和 `toolCall`。V3 会等待待处理的历史处理完毕，再评估该调用。在同一线程上注入下一批之前，请先等待裁决。V3 会拒绝 `rootEvidence`。

下面的工作智能体示例使用对话记录审查器，且 app-server 启动时 Guardian V3 处于禁用状态。启动一个专用的临时线程，并用 `thread/inject_items` 注入已归档工作智能体的历史。在审查请求中提供操作和父级消息。

```json
{
  "method": "thread/guardianReview",
  "id": 1,
  "params": {
    "threadId": "<ephemeral-thread-id>",
    "toolCall": {
      "type": "function_call",
      "name": "exec_command",
      "call_id": "pending",
      "arguments": "{\"cmd\":\"git ls-files\"}"
    },
    "rootEvidence": {
      "messages": [{ "role": "user", "text": "List the tracked files." }],
      "missingUserInstructions": false,
      "missingAssistantContext": true
    }
  }
}
```

按顺序提供有界的根消息，角色为 `user` 或 `assistant`。根据来源设置两个省略标志。服务器会将原生根部分与工作智能体的对话记录一起渲染。每次审查都要发送该证据。证据不变时，审查器可以保留其私有历史。更改或省略证据会使该历史失效。父级消息绝不会进入工作智能体的历史。在使用结果之前，请同时检查 `usedRootEvidence: true` 和预期的 `callId`。较旧的服务器可能会忽略父级证据，只审查注入的历史。该结果衡量的是所提供的录制内容在线程当前策略、工具目录和环境下的情况。它不授予执行该调用的任何权限。对 V2 工作智能体的直接客户端输入仍然受限。

## 线程采样

`thread/sample` 需要启用 `experimentalApi`。设置 `stream: true` 可在发起请求的连接上接收 `thread/sample/textDelta` 通知。每条通知包含原始 JSON-RPC `requestId` 和文本 `delta`。评论（commentary）和推理内容不包含在内。

最终 RPC 响应仍包含完整的采样内容和 token 用量。请将增量视为临时内容；如果请求失败或最终 `text` 为 null，则丢弃它们。省略 `stream` 或将其设为 `false`，则只接收最终响应。

# 线程移除

`thread/archive` 和 `thread/delete` 会拒绝移除实时内部工作智能体的尝试，并返回 JSON-RPC 错误 `-32600`。工作智能体的关闭由其所有者控制。例如，在客户端尝试归档或删除 Guardian 审查器之后，它对其父对话仍然可用。

所有者释放工作智能体后，其已保存的对话可以正常归档或删除。由客户端控制的普通线程保持其现有行为。

## 环境信息（实验性）

`environment/info` 通过 `environmentId` 连接到已配置的环境，并返回检测到的 `shell` 以及默认 `cwd`，后者为规范的环境原生 `file:` URI。连接失败以请求错误的形式返回。连接后，实时元数据请求的超时时间为 30 秒。超时会关闭所探测的连接，并启动正常的会话恢复，但不会重试失败的请求。

## 用户验证（实验性）

对于随附的进程内 TUI 会话（`codex-tui`）和本地 stdio 桌面会话（`Codex Desktop`），当设备具有受支持的生物识别硬件并启用了 `experimentalApi` 时，Codex app-server 会向宿主拥有的插件服务通告 `openai/elicitation.userVerification`。这是 app-server 的决定，与是否存在密钥无关；TUI/Desktop/移动端不通告此 MCP 能力。移动端集成需要单独发布。其他客户端和网络连接不会获得此模式，即使客户端名称可识别也是如此。在向桌面会话发送验证请求之前，请先部署能够处理带类型的验证请求、取消以及迟到证明的 GUI。通用的 `experimentalApi` 启用标志并不能识别 GUI 版本是否兼容。

原生 `openai/userVerification` 征询请求在经过 MCP 传输和 `mcpServer/elicitation/request` 时会保留可选的 `_meta` JSON。客户端可以将此元数据用于扩展专属的呈现，并且必须继续接受没有该元数据的请求。元数据不会改变质询字节，也不会改变接受响应中返回的证明。

本地 UI 客户端使用五个方法。它们需要启用现有的 `experimentalApi`。在不受支持的平台上，或缺少所需的 ChatGPT 账号身份时，本地提供方会报告 `unavailable/providerUnavailable`。

| 方法                      | 参数                              | 结果                                                    |
| ------------------------- | --------------------------------- | ------------------------------------------------------- |
| `userVerification/status` | `{}`                              | `{credentialId, unavailableReason, unavailableMessage}` |
| `userVerification/enroll` | `{}`                              | `{credentialId, algorithm?, publicKey?}`                |
| `userVerification/delete` | `{}`                              | `{}`                                                    |
| `userVerification/verify` | `{challenge, title, description}` | `{proof: {credentialId, signature}, biometricType}`     |
| `userVerification/cancel` | `{requestId}`                     | `{}`                                                    |

status 读取本地就绪情况，不会弹出提示，也不会联系后端。`unavailableReason` 为 null 表示本地检查已通过，而不表示注册有效。不受支持的平台和缺失的账号身份会在 status 响应的 `unavailableReason` 字段中报告。注册（enroll）会创建或复用本地密钥，并返回其公开元数据。`publicKey` 是无填充的 base64url SPKI-DER；`algorithm` 为 `ecdsaP256Sha256X962`。在实验性发布期间，为兼容较旧的 app-server，`algorithm` 和 `publicKey` 是可选的。当前的服务器会填充这两个字段；调用方在进行后端注册之前，必须检查两者都存在且非 null。受信任的 UI 宿主负责后端注册：获取注册质询，用 `userVerification/verify` 对其签名，检查证明的 `credentialId` 与此响应匹配，然后将公开元数据和证明提交给后端。本地成功不等于服务器注册成功。调用方必须在整个流程中保持同一个已认证账号，并在重试之前对不确定的注册状态进行核对。删除会移除本地密钥；后端撤销由调用方负责。注册和删除共同协调凭据的生命周期；调用方不需要单独发出生成或轮换命令。身份来自已认证的账号；此 API 不公开可由调用方选择的作用域。

verify 使用 P-256 ECDSA 和 SHA-256 对解码后 1–4096 字节的质询进行签名。质询和 DER 签名使用无填充的 base64url。标题为 1–256 个 UTF-8 字节；描述最多 4096 字节。UI 在调用前须就该展示上下文取得批准。verify 不要求存在待处理的征询；拥有自己的验证器的 UI 可以直接在征询响应内容中返回证明。调用流程负责检查待处理的请求，并丢弃迟到的证明。原生的 enroll、delete 和 verify 接受本地 stdio 和进程内连接。WebSocket 和远程控制对端必须使用自己设备上的验证器；status 仍可用于查询本地就绪情况。丢弃嵌入式 RPC、断开连接或更改身份验证都会取消其原生操作。响应在等待出站队列容量之后，会重新检查所捕获的身份。取消或解决某个征询本身并不会停止单独的 `userVerification/verify` RPC。当审批被取消或解决时，GUI 必须使用 `userVerification/cancel` 取消该 RPC，并丢弃迟到的证明。请求 ID 和确认的语义请参见[取消用户验证](#user-verification-cancellation-experimental)。每个 app-server 只运行一个原生工作进程。如果操作系统调用在取消或超时后仍处于活动状态，后续本地操作会返回 `failed/providerError`，直到该工作进程退出。

失败使用常规的 JSON-RPC 错误信封，并带有封闭的 `{type, reason}` 数据：`invalidRequest`、`unavailable`、`cancelled` 或 `failed`。UI 客户端应根据这些值而非消息文本进行分支处理。原生诊断载荷保持私密。

## 本地 rollout 压缩

实验性的 `rollout/compress` 方法不接受参数，在为 app-server 的本地 rollout 存储调度一次尽力而为的后台处理后，立即返回 `{}`。它不会更改 `features.local_thread_store_compression`，也不要求启用该启动标志。非本地线程存储不支持此方法。

工作进程保留其现有的冷文件检查、维护锁和写入锁、并发上限以及冷却时间。确认并不意味着已完成，也不意味着有任何文件被压缩；失败通过现有的日志和指标报告。没有进度通知，也没有取消 API。共享此 Codex 主目录的客户端必须支持压缩的 rollout 文件，包括共享的历史。

## 本地 Codex 策略

`configRequirements/read` 在 `requirements.allowLocal` 中报告有效的 `allow_local` 要求。当 `requirements` 为 `null` 或较旧的服务器省略该字段时，客户端应使用 `true`。当该值为 `false` 时，Core 会拒绝在此设备上初始化会话，即使使用远程执行器也是如此。这会阻止 `thread/start`，以及对未加载线程的 `thread/resume`。客户端仍可通过 `thread/read` 并带上 `includeTurns: true` 来显示已保存的历史。启动检查不会撤销已加载的会话。

## 工作区公告

`configRequirements/read` 在 `requirements.workspaceAnnouncements` 中返回受管要求里有效的 `[[workspace_announcements]]` 条目。每个条目都有稳定的 `id` 和一条 `message`。列表保留文件中的顺序。列表缺失或为 null 时，应视为没有配置公告。

管理员可以在 `requirements.toml` 中分别设置 `title` 和 `button_label`。响应将它们公开为 `title` 和 `buttonLabel`。对于每个缺失或为 null 的字段，请使用客户端的默认文本。`buttonLabel` 只设置关闭按钮的文字，不设置其动作。

`message` 最多可包含 500 个 Unicode 字符。`title` 和 `button_label` 各自最多可包含 100 个。三者在提供时都必须非空白。

## 模型提供方准入

当 `features.fast_mode` 和 `features.ultrafast_mode` 分别独立控制 Fast 和 Ultra Fast 时，`configRequirements/read` 会报告 `supportsIndependentSpeedModes: true`。较旧的服务器会省略此字段，并将 Fast 模式用作共享的速度开关。缺失单项特性要求不会带来额外限制；模型支持哪些服务层级仍由模型目录决定。

现有线程保留其提供方配置。当受管的 `model_provider` 或 `model_providers` 要求不再与该配置匹配，或无法加载时，输入类 RPC 会拒绝请求。这涵盖回合启动/引导、审查、压缩、手动启动队列以及活动目标更新。实时连接使用单独的路由配置，不在此处检查。中断、停止实时会话以及暂停/清除目标仍然可用。

即使默认提供方不同，恢复和输入也会使用线程已保存的提供方。冷恢复会从配置中解析已保存的提供方。已加载的线程使用其保留的提供方配置，并在接受输入之前检查当前受管策略。JSON-RPC 错误的 `data` 在提供方缺失时包含 `modelProviderNotConfigured`，在与强制策略冲突时包含 `modelProviderPolicyConflict`。当输入被阻止时，客户端可以使用 `thread/read` 显示历史。显式选择不同提供方的恢复请求无法更改线程已保存的提供方。

## 受管网络要求

在 `requirements.toml` 中，将共享的网络约束直接放在 `[permissions.network]` 中，与 `[permissions.filesystem]` 并列：

```toml
[permissions.network]
enabled = true
```

在合并受管要求之前，Codex 会在每个来源内将 `[network_proxy]` 及其别名 `[experimental_network]` 读作 `[permissions.network]`。在任一表名下，通过域名语法选择合并操作：`allowed_domains` 和 `denied_domains` 各自替换之前的同类列表。同时出现在两个最终保留的列表中的主机会被拒绝，即使在两个列表之间出现了带键的授权也是如此。对于按主机更新，请使用 `[permissions.network.domains]`（或旧版表的 `domains` 映射）。共享选择器由来源优先级决定；非空列表替换后，无关的带键规则依然保留。最终保留的 `allowed_domains = []` 会清除较低层级的受管授权。空的域名映射不贡献任何更新。这两种操作都不会改变 `managed_allowed_domains_only`。对镜像声明进行分层时，两份副本应使用相同的域名操作。指定 Unix 套接字路径时，各来源应使用相同的网络表写法。每一层最多使用一种顶层写法。如果某一层还设置了 `[permissions.network]`，则两个表必须描述相同的策略。`configRequirements/read` 在 `requirements.network` 中返回结果。

在 `config.toml` 中，`[features.network_proxy]` 配置代理，而 `[permissions.<profile>.network]` 配置某个 profile 的网络设置。受管要求保持独立，并覆盖冲突的 profile 设置。它们可以在不启用该特性的情况下启动代理；特性设置仅在启用该特性时适用。

在 `requirements.toml` 中，`network` 与 `filesystem` 一样是保留名称。升级之前，请重命名任何名为 `network` 的受管 profile，并更新对它的引用。空的 `[permissions.network]` 会被拒绝，因为它与旧的空 profile 无法区分。没有共享网络设置时，请省略该表。`config.toml` 中仍允许使用名为 `network` 的 profile。

在每个客户端和策略验证层都支持所选的新写法之前，策略发布方必须继续使用 `[experimental_network]`。较旧的客户端或中间层可能会忽略或剥离 `[network_proxy]` 或 `[permissions.network]` 中的约束；中间层还可能跳过宿主本地验证。此次读取端变更不会迁移已发布的策略包，也不会对其进行版本限制。

# Amazon Bedrock 身份验证

Bedrock 设置和登录接受可选的 `providerId`：`amazon-bedrock`（Mantle）或 `amazon-bedrock-runtime`。为保持兼容，省略或传 `null` 会选择 Mantle。如果所选提供方配置了 `aws.credential_export`，设置和登录会返回错误，且不更改配置或已保存的凭据。选择其他凭据来源之前，请先移除导出器配置。`aws.credential_export` 和 `aws.profile` 不能同时配置。

应用网络限制适用于每个 AWS 凭据和区域 HTTP 请求，以及 Bedrock 目标。带有显式区域的静态访问密钥不需要凭据发现。AWS profile 的 `credential_process` 命令由 AWS SDK 运行；其网络流量不在应用 HTTP 策略的范围内。已配置的凭据导出器和 AWS 重新认证命令要求应用策略不受限制；策略撤销会取消它们正在进行的工作。

Bedrock 登录或设置之后，客户端可以用 `{}` 调用实验性的 `account/bedrock/checkGovCloudRequirements`。服务器会重新加载配置和要求，并返回 `{ isGovCloud, shouldWarn }`。显式配置的官方 Bedrock 端点主机名决定区域；如果没有 URL 或使用自定义代理 URL，该检查会使用当前身份验证状态解析 AWS 区域。它不会重新加载已保存的凭据，也不会更改登录策略。对于 GovCloud，此建议性检查要求仅 API 登录，并启用受管应用网络限制，且对活动 Bedrock 端点的域名有显式允许条目。非 Bedrock 提供方和商业区域的两个字段均返回 `false`。配置或区域解析失败会返回 RPC 错误。此检查不会阻止登录，也不为整个网络配置提供认证保证。

## 已存储线程的附件

- `thread/attachment/add` — 在不加载线程的情况下，向已存储的线程添加持久资源引用。使用相同附件类型和标识键的重复写入会返回现有附件。
- `thread/attachment/list` — 以游标分页请求列出一个已存储线程的附件，包括未加载的线程。
- `thread/attachmentOwner/list` — 查找具有完全匹配的附件类型和标识键的已存储线程，支持游标分页和可选的归档过滤器。
- `thread/attachment/remove` — 按线程、附件类型和标识键移除附件；返回 `{}`。
- `thread/attachment/updated` — 在创建或移除附件后广播的通知；包含线程、附件标识、附件 ID 和操作。

### 示例：管理已存储线程的附件

附件记录当前与线程关联的资源，独立于对话历史。客户端可以一次针对一个已存储的线程添加、移除和列出附件，而无需恢复这些线程。添加或移除附件不会创建或删除底层资源，也不会改写历史。附件由其线程、`attachmentType` 和 `identityKey` 幂等地标识。对于拉取请求，客户端应复用规范的应用标识 `JSON.stringify([canonicalHostname, lowercaseOwner, lowercaseRepository, pullRequestNumber])`，以便各界面上的添加和移除保持一致。

```json
{ "method": "thread/attachment/add", "id": 20, "params": {
    "threadId": "thr_123",
    "attachmentType": "pull_request",
    "identityKey": "[\"github.com\",\"openai\",\"codex\",123]",
    "payload": { "url": "https://github.com/openai/codex/pull/123" }
} }
{ "id": 20, "result": {
    "outcome": "created",
    "attachment": {
        "id": "01984de2-8f74-7c91-a3b2-5c5e937cf318",
        "attachmentType": "pull_request",
        "identityKey": "[\"github.com\",\"openai\",\"codex\",123]",
        "payload": { "url": "https://github.com/openai/codex/pull/123" },
        "createdAt": 1750000000
    }
} }

{ "method": "thread/attachment/list", "id": 21, "params": {
    "threadId": "thr_123",
    "limit": 100
} }
{ "id": 21, "result": {
    "data": [{
        "id": "01984de2-8f74-7c91-a3b2-5c5e937cf318",
        "attachmentType": "pull_request",
        "identityKey": "[\"github.com\",\"openai\",\"codex\",123]",
        "payload": { "url": "https://github.com/openai/codex/pull/123" },
        "createdAt": 1750000000
    }],
    "nextCursor": null
} }

{ "method": "thread/attachment/remove", "id": 22, "params": {
    "threadId": "thr_123",
    "attachmentType": "pull_request",
    "identityKey": "[\"github.com\",\"openai\",\"codex\",123]"
} }
{ "id": 22, "result": {} }

{ "method": "thread/attachment/updated", "params": {
    "threadId": "thr_123",
    "attachmentType": "pull_request",
    "identityKey": "[\"github.com\",\"openai\",\"codex\",123]",
    "attachmentId": "01984de2-8f74-7c91-a3b2-5c5e937cf318",
    "operation": "deleted"
} }
```

`thread/attachment/list` 接受一个 `threadId`，每页最多返回 100 个附件，按创建时间和附件 ID 排序。使用 `nextCursor` 和相同的 `threadId` 继续请求，直到游标为 `null`。每个线程最多可保留 100 个附件。移除附件会为新附件腾出一个名额。

`thread/attachmentOwner/list` 执行反向查找：传入 `attachmentType` 和 `identityKey`，即可获得 `data: [{threadId, archived}]` 和 `nextCursor`。省略 `archived`（或传入 `null`）会同时包含活动线程和已归档线程；`false` 选择活动线程，`true` 选择已归档线程。在后续的游标页上使用相同的标识和归档过滤器。该查找只覆盖此 app-server 所配置的线程存储，不覆盖其他宿主或存储。结果描述的是当前的关联关系，不能作为原子的资源清理检查：附件在查找之后可能会改变。

非临时分叉会复制源线程的当前附件，即使在较早的回合处分叉也是如此。副本具有新的附件 ID 和创建时间戳，但保留相同的资源标识和载荷。客户端通过 `thread/started` 上的 `forkedFromId` 检测分叉，并用新的线程 ID 调用 `thread/attachment/list` 来加载其附件。分叉复制不会为每个附件发出更新；显式的添加/移除操作仍会发出。发布分叉之前会等待复制完成，但复制是尽力而为的：复制失败会被记录到日志，对话分叉则会成功，只是不带附件。此后，两个线程各自的关联关系可以独立变化；所引用的资源本身不会被复制。恢复分叉不会重复复制。

使用同一线程 ID 的附件创建和删除请求会跨连接串行化。发起请求的客户端会在紧凑更新广播之前收到其响应；重复创建或删除不存在的附件不会发出更新。删除所属线程会在同一生命周期互斥下移除其附件；此后，排队中的附件变更会报告找不到该线程。

# 线程插件设置

在 `thread/start` 配置中，具名插件条目（例如 `"notes@market": {}`）会列出该插件。没有显式的 `enabled` 标志时，它继承默认值。

在有效的线程配置中，空的 `plugins._default` 表示 `enabled = true`。省略 `plugins._default` 则不设置回退值。

`plugin/list`、`plugin/installed`、`plugin/read` 和 `plugin/share/list` 返回的插件摘要会报告有效的 `enabled` 状态。配置了 `plugins._default.enabled` 时，显式的 `plugins."<plugin-name>@<marketplace-name>".enabled` 会覆盖该默认值；在其来源处被禁用的插件保持禁用。当 `_default` 不存在时，显式的 `enabled: false` 仍会禁用该插件，但不更改其安装或账号设置。其他插件设置（包括已记住的工具审批）会继承激活默认值，除非显式设置了 `enabled`。`plugin/search` 保留其发现行为：结果报告 `enabled: false`，同时保留其安装状态。远程 `plugin/install` 仍会安装被策略禁用的软件包，但会跳过 MCP 和 Apps 的身份验证设置，且不写入 `enabled` 覆盖。

`thread/settings/update` 和 `turn/start` 接受 `disabledPluginIds`，即由 `plugin/list` 返回的 `PluginSummary.id` 值组成的列表，格式为 `<plugin-name>@<marketplace-name>`。所提供的列表会替换当前选择。省略或传 `null` 会保留它，`[]` 则清空它。

在线程或执行器配置中将插件的 `enabled` 标志设为 `false`，其本身并不会隐藏由 Apps 独立提供的工具。使用 `disabledPluginIds` 时，Core 还会隐藏那些连接器 ID 能与被排除插件关联起来的 Apps 工具。与另一个已启用插件共享的连接器仍然可见，除非其规范所有者被排除。

可从 `thread/settings/updated` 通知中的 `threadSettings.disabledPluginIds`，或从 `thread/start`、`thread/resume` 和 `thread/fork` 响应中的 `disabledPluginIds` 读取该选择。选择在恢复后依然保留。分叉会从所请求的分叉边界处保留的历史中恢复该选择。

# 环境设置

`turn/settings/update` 可以替换正在运行的回合中后续步骤所使用的环境；已经开始的步骤和未来的回合不变。`thread/settings/update` 更改未来回合的选择，而不影响正在运行的回合。两者都接受与 `turn/start` 相同的 `environments` 列表：省略或传 `null` 保留选择，`[]` 清空选择。线程设置请求如果提供了 `cwd` 而没有显式的环境列表，则会为该目录选择默认环境。所选环境继承线程的配置。

`thread/settings/update` 在 Core 接受更新后返回成功，包括选择未变的情况。拒绝以请求错误的形式返回。`thread/settings/updated` 报告有效的变更，包括有序的 `environments` 选择，它不是针对每个请求的确认。使用这些设置 API 时，每个请求独立更新一个作用域。

受信任的 stdio 宿主可以使用实验性的 `thread/environment/attach` RPC，将已准备好的执行器添加到正在运行的线程，包括原生子线程。传入 `threadId`、其活动的 `turnId`、已注册的 `environmentId` 和 `cwd`。该 RPC 在将环境同时添加到活动回合和线程默认值之后返回 `{}`。所添加的环境从下一个模型步骤开始可见，并由后续回合继承。

如果线程已有 A，宿主可以在一次工具调用中先附加 B，再附加 C。之后，线程可以通过向 `exec_command` 传入 `environment_id` 来指定 A、B 或 C。每个线程都有自己的选择。如果回合仍处于活动状态，请求可能在工具调用被取消之后完成。宿主管理执行器的生命周期，并在新会话中恢复线程时提供这些选择。

# 已弃用的线程个性设置

`thread/start`、`thread/resume`、`thread/settings/update` 和 `turn/start` 仍接受 `personality`，但 `friendly` 和 `pragmatic` 不再选择风格。对于每个模型，`model/list` 都返回 `supportsPersonality: false`。

当 Codex 从模型目录准备指令时（例如启动线程或切换模型时），`none` 会移除字面的 `# Personality` 部分。就此而言，设置 `friendly` 或 `pragmatic` 可以取代先前的 `none` 设置。更改该设置不会改写线程的现有指令，也不会更改显式提供的基础指令。旧的 `features.personality` 标志会被忽略。

# MCP 服务器启动

`mcpServer/startupStatus/updated` 报告每个服务器的启动状态。在 `ready` 或 `failed` 时，`durationMs` 给出该服务器本次启动尝试所用的毫秒数，即使多个通知同时到达也是如此。没有新的测量值时它为 null，包括复用连接、`starting` 和 `cancelled` 的情况。较旧的服务器会省略该字段。

远程控制会对 ChatGPT iOS 和 Android 客户端跳过这些通知。它们仍可请求 `mcpServerStatus/list`。

# MCP 服务器状态

对于 HTTP 服务器，`mcpServerStatus/list` 在 `httpUrl` 中返回完整的已配置端点，并在 `httpOrigin` 中返回其源。对于 stdio 服务器，两者均为 null。较旧的服务器可能会省略 `httpUrl`。

`mcpServerStatus/list` 会为每个已初始化的 MCP 服务器返回 `serverCapabilities`，在 `full` 和 `toolsAndAuthOnly` 两种详细程度模式下均如此，包括限定线程范围的读取。这是服务器所通告的 MCP 能力对象，包括其 `extensions` 映射。连接未成功初始化时它为 null；能力绝不会从工具推断，也不会从共享目录缓存中复制。

传入 `serverName` 可只发现该服务器。带有 `threadId` 时，请求会在任何待处理的运行时刷新之后，复用线程当前的 MCP 连接和工具目录；随后发现过程只等待该服务器。没有 `threadId` 时，发现过程会为所选服务器创建连接。未知名称会返回空页。省略 `serverName` 会保留对全部服务器的发现。

传入 `connectorId` 可只保留 `_meta.connector_id` 或 `_meta.connectorId` 与该字符串完全匹配的工具。如果所选服务器没有匹配的工具，则返回空的 `tools` 映射。该服务器仍会报告其身份验证和发现状态。每一页都要重复该过滤器。省略它或传入 `null` 会返回所有工具。

# MCP OAuth 登录

`mcpServer/oauth/login` 只返回 HTTP(S) 授权 URL。使用其他 scheme 的授权端点会在客户端注册或返回 URL 之前失败。

# 线程回滚

`thread/rollback` 已从 API 中移除，包括其请求和响应类型。相关请求走通用的未知方法拒绝路径。对于分页线程，请改用 `thread/revert`。

现有 rollout 可能包含历史上的 `ThreadRolledBack` 事件。其重放和迁移仍受支持，因此恢复、读取和分叉这些线程会保留留存下来的历史。这种磁盘兼容性并不要求恢复对新的 `thread/rollback` 请求的支持。

# 重新加载 MCP 配置

当已加载的线程拒绝刷新后的企业策略时，`config/mcpServer/reload` 会返回错误。拒绝策略的线程会保留其先前的配置层，并禁用企业 MCP。在报告拒绝之前，其他已计划的线程刷新会先处理完，因此出现错误并不意味着没有应用任何更改。请先修正策略，再重试重新加载。

# 企业登录

调用 `mcpServer/oauth/login`，传入直接配置的服务器的 `name` 及其已连接的 `threadId`。打开返回的 `authorizationUrl`，并通过 `loginId` 匹配 `mcpServer/oauthLogin/completed`。启动另一次企业登录会取消之前的尝试，并等待其回调监听器关闭。使用 `account/login/cancel` 可显式取消。成功后请启动全新的会话，以使用已保存的授权。

# 账号身份

`account/read` 会随 `account` 一起返回可为 null 的 `userId`。对于 ChatGPT 和个人访问令牌会话，这是来自已认证账号元数据的规范 ChatGPT 用户 ID（在可用时）。仅 API 会话和已退出登录的会话返回 `null`。该 ID 与响应的其余部分属于同一个账号快照。客户端还应接受较旧 app server 中该字段缺失的情况。PAT 会话仍然不会从 `getAuthStatus` 返回 bearer 令牌。

实验性的 `account/voiceSettings/read` 方法返回所选的 ChatGPT 语音，以及可用的语音 ID、显示名称、描述、口音和预览 URL。传入可选的 `spokenLanguage` 可请求本地化预览。将 ID 以 `{ "voice": "juniper" }` 的形式传给 `account/voiceSettings/write` 即可保存。两个方法都使用所连接 app-server 的 ChatGPT 账号，包括客户端连接到远程宿主的情况。

## 本地实时通话

对于已接受的 Live offer，请发送 `thread/realtime/start`，版本为 `v3`，传输方式为 `{ "type": "existingCall", "callId": "live_…", "useVoiceBackendObserver": true }`。服务器选择观察者端点并对连接进行身份验证。省略该标志或将其设为 false 会保留普通观察者。只有嵌入式 Core 和 stdio 连接可以请求此观察者。

# 所选工作区的路由

`account/securitySetup/read` 会为已保存的 ChatGPT 登录返回一条可选的、由后端负责的安全提醒。返回的通知包含其账号 ID 和用户 ID；客户端必须在账号变更后将其丢弃，并在渲染之前验证其文案和操作 URL。不符合条件、不可用和超时的读取会返回 `notice: null`。较旧的 app-server 可能不支持此可选读取。

实验性的 `account/read.workspaceRouting` 响应字段返回所选 ChatGPT 工作区的 `chatgptAccountId`、解析得到的 HTTPS `backendOrigin`，以及后端提供的 `accountRoutingOverride`。路由值为 `us`、`us_cr` 或显式的 `NO_CONSTRAINT` 值。仅 API 账号和已退出登录的账号返回 `null`，且不需要 `accounts/check`。

App-server 会在启动时为已保存的 ChatGPT 登录发现路由，也会为新登录或工作区切换发现路由。要求和路由就绪后，它会发送现有的 `account/updated` 通知。新初始化的连接也会在已保存工作区的路由就绪后收到此通知，包括发现过程在连接初始化之前就已完成的情况。当已认证所有者的代次未变时，此初始通知带有 `reason: "workspaceRoutingReady"`。登录、退出登录和工作区切换通知包含 `reason: null`。随后客户端重新读取 `configRequirements/read` 和 `account/read`。没有所选工作区 ID 的已保存 ChatGPT 凭据会保留其账号信息，并返回 `workspaceRouting: null`；app-server 不会根据后端的默认账号猜测工作区。对所选工作区的发现失败（包括较旧后端的字段缺失或为 null）会返回 `account/read` 错误。它们绝不会产生成功的无限制结果。之后的读取会重试失败的发现。退出登录会清除缓存的路由，来自先前身份验证所有者的结果会被丢弃。对同一已知用户和工作区的令牌刷新会使缓存的路由失效，但不会取消发现或导致登录失败。发现之后会重新加载配置；如果后端、模型提供方或必需后端发生变化，则拒绝该结果，以便下次读取针对当前配置进行发现。账号通知在等待出站队列容量之后，会重新检查身份验证所有者的代次。被取代的登录尝试会发出失败的 `account/login/completed` 事件，而不是静默丢弃完成通知。通知始终是快照：客户端应重新读取当前的账号和要求状态，而不应将排队中的通知视为授权。

路由按 scheme、主机和有效端口比较源，忽略 API 路径。必需的 `chatgpt_base_url` 必须与发现结果匹配；如果两者都未提供源，`NO_CONSTRAINT` 会使用已配置的基础 URL。

Responses HTTP（包括压缩）和 WebSocket 会等待发现完成，并保留 API 路径。Guardian v2 分类器的 HTTP 和池化 WebSocket 使用相同的路由。HTTP 重定向会被拒绝。`us` 和 `us_cr` 会设置 `X-OpenAI-Account-Routing-Override`；`NO_CONSTRAINT` 则省略它。

API 密钥提供方和显式使用外部身份验证的提供方会绕过发现。使用 ChatGPT 身份验证的自定义目标需要先进行发现，然后才能被视为独立目标。更改绑定到工作区的线程的引导源需要新建线程。

## Windows 沙箱实现的选择

`windowsSandbox/setupStart` 仅适用于旧版的 `elevated` 和 `unelevated` 后端。选择 MXC 时，`windowsSandbox/readiness` 会报告 `ready`，因此客户端不会提供旧版设置。`allowedWindowsSandboxImplementations` 要求只管控旧版后端，不限制 MXC。其 `mxc` 枚举成员为保持线路兼容而保留，但不会发出。非 Windows 宿主报告 `notConfigured`。

MXC 使用标准的 `command/exec` 流式传输和进程控制路径，启用 `tty` 时还包括 ConPTY。旧版 Windows 缓冲式沙箱对进程控制和自定义输出上限的限制不适用于 MXC。

### 网关 OAuth 登录

提供方可以通过浏览器登录、设备授权或凭据导出命令获取其网关令牌。具有网关登录 UI 的客户端应设置 `initialize.capabilities.explicitGatewayOauth: true`，完成初始化，并在发送需要身份验证的请求（包括启动时的 `model/list` 和推理请求）之前成功调用 `account/gatewayOAuth/read`。在每个新连接上都要重复此探测。仅凭 `initialize` 成功并不能确认支持：较旧的服务器可能会忽略未知能力，并保留自动浏览器登录。

对 `account/gatewayOAuth/read` 和 `explicitGatewayOauth` 的支持是一起引入的，因此读取成功即可确认支持，即使 `required` 为 `false` 或 `status` 为 `notReady` 也是如此。返回的状态决定是否需要登录；它与能力检查是分开的。如果探测因该方法不受支持而失败，请要求升级服务器。其他错误和超时同样会使需要身份验证的请求保持阻塞，直到某次探测成功；不要静默回退到自动登录。

启用显式登录后，app-server 会刷新现有凭据，但只有 `account/gatewayOAuth/login` RPC 会启动浏览器授权。需要登录的请求会立即失败，以便客户端提供该流程。

配置 `[model_providers.<id>.gateway_oauth.credential_export]`，可在首次使用时通过命令获取网关访问令牌。设置 `command`、可选的 `args` 和可选的 `timeout_ms`（默认 30000）。该命令将一个访问令牌打印到 stdout。Codex 将其缓存在内存中，并应用已配置的网关标头或 cookie。请在 `credential_export` 与 OAuth 设置（例如 `authorization_url`、`token_url` 和 `client_id`）之间二选一。如果命令失败，请求会返回导出错误。请使用直接的推理和目录 URL，因为命令凭据要求同源目录访问，并拒绝 HTTP 重定向。在推理返回 HTTP 401，或 WebSocket 升级被以状态 401 拒绝之后，Codex 会清除缓存的导出结果，并为重试重新运行一次该命令。

省略该能力或将其设为 `false` 的客户端（包括 TUI）允许在初始化后自动进行浏览器授权。如果提供方支持设备授权，且 app-server 环境倾向于使用它，则请求会立即失败并返回登录说明。启动时的凭据读取无法在初始化之前打开浏览器。显式启用在进程内由使用相同主目录和网络配置的网关管理器共享，之后省略该能力的连接无法撤销它。

要在 TUI 中恢复，请使用同一提供方启动 `codex`，登录，然后重试请求。如果 `[model_providers.<id>.gateway_oauth]` 的登录没有启动，请运行 `codex --no-daemon`。这样，即使共享守护进程是无头的，Codex 也能打开当前终端可用的浏览器。

- `account/gatewayOAuth/read` 返回所选的 `providerId`、`providerName`、`required`、`supportsDeviceAuth`、`status` 和 `error`。`required` 表示此提供方使用网关 OAuth，包括已登录的情况。使用凭据导出器时，`required` 为 false，`status` 为 null。此读取不会刷新令牌或打开浏览器。`supportsDeviceAuth` 表示已配置设备授权端点。较旧的服务器会省略此字段。`notReady` 表示凭据尚未就绪。`succeeded` 表示已保存的凭据在本地可用，而不表示已验证过网关请求。读取能够观察到共享同一主目录的其他进程所保存的可用替换凭据。
- `account/gatewayOAuth/login` 启动浏览器授权，并在保存凭据后返回 `{"prompt": null}`。需要 OpenAI 身份验证的提供方必须先有主账号。登录进行期间，第二个登录请求会失败。发起连接会收到带有 `authUrl` 的 `started` 通知；客户端必须在能够访问服务器回调端口的浏览器中打开该 URL。传入 `deviceAuth: true` 可使用设备授权。如果已保存的凭据可以复用或刷新，`prompt` 为 null。否则，它会在批准之前返回包含 `verificationUrl`、`userCode` 和 `loginId` 的 `prompt`。尝试成功或失败时，发起连接会收到带有该登录 ID 的 `account/gatewayOAuth/changed`。登录要求连接接受这些通知。
- `account/logout` 还会清除所选提供方的本地 Gateway OAuth 会话。它会清除已保存的凭据和当前 app-server 缓存的会话。其他正在运行的进程可能会继续使用缓存的凭据，直到它们重新加载、刷新或重启。退出登录不会触及提供方配置和外部凭据导出器。它不会取消正在进行的流，也不会在身份提供方处撤销授权。
- `account/gatewayOAuth/cancel` 取消发起调用的连接上的登录，并在活动登录释放其槽位后返回 `{}`，这样客户端就可以立即启动另一次登录。关闭该连接同样会取消其登录并释放回调监听器。取消会使待处理的登录请求失败。
- `account/gatewayOAuth/changed` 报告 `notReady`、`started`、`succeeded` 或 `failed`，并带有可选的 `error`。通知会标识共享已变更网关凭据的每个已配置提供方，即使它不是当前默认值。客户端可以在连接时以及更改配置后读取就绪情况。通知遵循标准的按连接 `optOutNotificationMethods` 设置。这些载荷绝不包含访问令牌、刷新令牌或设备授权凭据。

读取和登录接受可选的 `modelProvider`，例如 `{"modelProvider": "my_gateway"}`。省略参数、参数为 null，以及选择器省略或为 null，都会使用当前提供方。显式选择器使用启动时加载的提供方定义，并在读取凭据之前根据当前受管提供方策略进行检查。未知或被禁止的提供方会返回错误，而不是回退到当前提供方。登录在整个尝试期间都使用所选的提供方，即使默认值发生变化。取消不接受参数，并取消发起调用的连接上的活动登录，无论其提供方是什么。状态通知包含 `providerId`。在浏览器登录期间，推理请求会立即失败，并可在登录成功后重试。

`model/list` 在返回缓存的模型之前也会检查网关身份验证。如果身份验证失败，且目录的提供方与当前配置不同，它会要求客户端重启 Codex，以便目录和网关登录使用同一提供方。

## 应用网络策略

应用策略使用与智能体网络要求相同的受管 TOML 合并方式：较高优先级的层会覆盖冲突的值，包括 `enabled` 和每个域名权限，而不冲突的域名条目会保留。省略的值从较低层继承。合并后，存在的网络块默认为 `enabled = true` 和空域名映射，这意味着不允许任何外部目标。有效的 `enabled = false` 会禁用应用目标策略。域名键是精确的 ASCII 名称，在合并之前会规范化为不带末尾点的小写形式；通配符、URL、端口、无效权限以及规范化后重复的名称都会被拒绝。App-server 会在路由解析或连接工作之前，对其 HTTP 和 WebSocket 流量强制执行这些规则，包括重定向和复用的客户端。允许条目只允许以 HTTPS 或 WSS 访问该确切主机。智能体网络要求仍单独位于 `network` 中。

App-server 在显式的配置或账号重新加载时重新加载有效要求。重新加载时发现的本地变更或读取失败会撤销活动请求；要求未变时则保留这些请求。策略加载失败会阻止流量，直到要求成功加载。无效的请求或项目配置不会撤销无关的流量。账号变更会撤销未完成的请求，以及保留先前账号授权的客户端。策略更新还会停止对新近被拒绝目标的活动请求。在工作区策略加载期间，专用的身份验证客户端和要求发现客户端使用本地要求和确切的端点 URL。仅使用 API 密钥的部署不会发现 ChatGPT 工作区要求。

没有目标强制机制的 SDK 传输，包括 OTLP 导出器和 AWS 凭据发现/签名，在限制生效期间会被禁用。受支持的 HTTP、WebSocket 和代码模式 gRPC 请求使用共享的目标检查。由用户指示的 Git、SSH、shell 和其他子进程流量保留其现有的执行和沙箱策略。

### 启动期间登录配置服务器

当 Codex 为 `[gateway.auth]` 或 `[config_server.oauth]` 发现 OAuth 端点时，它会请求受保护资源的 `scopes_supported` 字段中列出的所有 scope。如果该字段不存在，Codex 不请求任何 scope。在同一 TOML 表中设置 `scopes` 可覆盖该列表，设置 `scopes = []` 则不请求任何 scope。显式的授权 URL 和令牌 URL 会跳过发现。

`codex app-server --print-startup-config` 在不启动 app server 的情况下读取要求。如果必需的配置服务器使用 OAuth 且需要新的授权，该命令会以错误退出，其 `data` 包含 `"reason": "configServer"` 和 `"action": "configServerLogin"`。

要在启动和登录之间共享 OAuth 发现结果，请启动 `codex app-server --startup-oauth` 并发送 `{"id":0,"method":"configRequirements/read"}`。结果是通常的要求响应，外加一个 `appServerVersion` 字段。该辅助程序执行与 `--print-startup-config` 相同的验证，并报告相同的错误。

这个专用的 stdio 连接每行接受一个 JSON 请求，无需 initialize 握手。每个回复都会回显字符串或整数请求 ID。如果读取报告 `configServerLogin`，请保持连接打开。

1. 用户选择登录后，发送 `{"id":1,"method":"account/gatewayOAuth/login","params":{"target":{"kind":"configServer"}}}`。辅助程序会从本地受管要求中解析目标。
2. 在此管道上，`account/gatewayOAuth/changed` 会以 `{"target":{"kind":"configServer"},"status":"started","authUrl":"..."}` 的形式发送浏览器交接信息。请在用户的桌面上打开该 URL。Rust 会处理回调、令牌交换和凭据存储。
3. 原始登录请求保持待处理状态，成功时返回 `{"prompt":null}`，失败时返回错误。要取消，请发送 `{"id":2,"method":"account/gatewayOAuth/cancel"}`。关闭 stdin 也会结束待处理的尝试。
4. 成功后，在同一管道上再次发送 `configRequirements/read`。辅助程序会使用已保存的凭据重新加载策略；如果服务器和代理设置仍然匹配，则复用 OAuth 发现结果。只有在验证要求之后，才能关闭管道并继续。较旧的客户端仍可在登录前后使用一次性命令。

# 账号用量读取中的提供方支出

将 `model_providers.<id>.usage_url` 设为受信任网关的 `GET /v1/usage/me` 端点的完整 URL。默认情况下，`account/rateLimits/read` 使用当前的非项目配置。传入 `threadId` 可选择已加载线程的提供方，包括任何线程专属的提供方定义。返回的限额由该提供方账号在各线程间共享。

对于受管 `[gateway]` 配置，Codex 会推导出 `<base_url>/v1/usage/me`。带有 `requires_openai_auth = true` 的自定义提供方会将 OpenAI API 密钥或 ChatGPT 登录用于用量查询，并同时使用任何已配置的网关 OAuth 凭据。只能配置受信任的 `usage_url`，因为它会接收这些凭据。内置的 OpenAI、GCP 和 Bedrock 提供方不支持 `usage_url`。

带有 `usage_url` 的提供方会跳过 ChatGPT 用量和重置额度。提供方错误绝不会回退到其他账号。第一方线程读取 ChatGPT 账号限额。

如果受管网关推导出的用量端点返回 HTTP 404，或者线程的提供方既没有 `usage_url` 也没有第一方身份验证，请求会以代码 `-32600` 失败，且 `error.data.reason` 设为 `"usageUnavailable"`。客户端可以隐藏用量，并且不应去掉 `threadId` 重试线程请求，因为那样可能会返回另一个账号的限额。未知线程、显式配置的用量 URL 返回 HTTP 404，以及其他网关失败都不带此 reason。当默认提供方没有 `usage_url` 时，省略 `threadId` 或传入 `null` 会保留现有的账号后端行为。

每月支出位于 `rateLimits.individualLimit` 和相应的 `rateLimitsByLimitId` 条目中。提供方返回 `unit: "usd"`、以精确十进制字符串表示的 `used` 和 `limit`、整数 `remainingPercent`，以及以 Unix 秒表示的 `resetsAt`。上限为零时，剩余 0%。对于没有上限的用户，为保持兼容，`limit` 为 `"unlimited"`，`remainingPercent` 为 100。对于无限额用户，客户端应显示已支出金额，并跳过百分比进度条和阈值警告。由于用量经过舍入，可能在达到上限之前就显示剩余 0%。请使用 `rateLimits.spendControlReached`（网关的 `reached` 标志）检查是否已达到上限。两个滚动窗口都保持为 null。

ChatGPT 支出控制也带有 `unit`（`"credit"` 或 `"usd"`）。当较旧的服务器省略它时，客户端应假定为 `"credit"`。

# 网关支出上限错误

当网关以 HTTP 429、`error.type: "usage_limit_reached"` 和 `error.code: "spend_limit_reached"` 拒绝推理时，回合会失败且不重试。`error` 通知和失败的回合都带有 `codexErrorInfo: "gatewaySpendLimitExceeded"`。请将所提供的 `TurnError.message` 显示为纯文本，以便用户看到网关的说明。当网关省略其消息或只发送空白字符时，Codex 会提供默认消息。

# 条目历史锚点

实时通知和回合历史返回相同的 `ThreadItem`。每个条目在 `type` 和 `id` 旁边都有 `startedAtMs` 和 `completedAtMs`。每个时间戳以 Unix 毫秒为单位；如果生产者尚未记录，则为 `null`。读取较旧服务器的客户端也可能遇到省略这些字段的条目。

`thread/items/list` 接受可选且可为 null 的 `cursor`：可以是先前响应中的不透明字符串，也可以是条目锚点，例如 `{"type":"item","itemId":"item-123"}`。条目锚点按所请求的分页顺序从该条目之后继续（不含该条目）：升序（默认）返回较新的条目，降序返回较旧的条目。它要求非空的 `turnId`；否则请求会返回无效参数（`-32602`），消息为 `turnId is required when cursor is an item anchor`。该条目必须属于线程可见历史中的那个回合。空的、未知的以及超出范围的条目 ID 会返回无效参数（`-32602`），消息为 `cursor.itemId does not identify an item in the requested history scope`。省略游标或游标为 null 会保留正常的首页行为。请用返回的不透明字符串 `nextCursor` 继续读取锚定的分页；响应字段和 `backwardsCursor` 的语义不变。

实验性客户端可以在带有 `turnId` 的 `thread/items/list` 上，或在 `thread/items/read` 上请求 `"deferOutput": {"commandExecution": true, "mcpToolCall": true}`。这些选项可以与 `deferImages` 组合使用。每个选项独立应用于已记录完成时间的条目，默认为 false。服务器会忽略未知选项。

- `commandExecution`：对于退出码为零且已保存输出非空的成功命令，返回 `item.aggregatedOutput: null`。
- `mcpToolCall`：对于输出非空且完全由无注解的纯文本块组成的成功工具调用，返回 `item.result.content: []`。如果调用带有应用资源 URI 或 UI、结果元数据、结构化内容、非文本块，或文本以 JSON 对象、数组或 Markdown 围栏开头，则保留完整结果。输出被延迟时，连接器标识仍保留在条目上。内置的 `codex_app` 服务器也会将其结果保持内联，因为 Desktop 会将这些调用渲染为原生工具，包括终端读取。

两种形式都会设置 `outputDeferred: true`。要检索已保存的输出，请使用回合 ID 和条目 ID 调用 `thread/items/read`，并省略 `deferOutput`。对于超过 64 KiB 历史上限的 MCP 结果，这会返回完成时保存的有界预览。

## 已保存账号与工作区切换（实验性）

`accountSession/list`、`accountSession/add` 和 `accountSession/switch` 方法要求连接具备 `experimentalApi` 能力。此能力独立于客户端的特性发布策略。客户端必须在其请求分发边界以及 UI 中强制执行该策略；app-server 不会评估桌面端的发布开关。其他显式启用实验性 API 的客户端可以调用这些方法，但须经过相同的身份验证、成员资格和账号策略检查。

对于受管 ChatGPT 登录，`accountSession/list` 返回不透明的 `sessionId` 值、显示元数据、每个已保存用户所选的工作区，以及 `activeSessionId`。设置 `refreshWorkspaceMetadata` 可获取活动用户的成员资格。服务器尚未通告完整的已保存账号管理契约。使用 API 密钥身份验证、外部身份验证以及已退出登录的会话无法添加登录。

用 `{}` 调用 `accountSession/add`，可在浏览器中授权第二个用户，同时保持当前用户处于活动状态。响应包含 `loginId` 和 `authUrl`；请将 `account/login/completed` 与该登录 ID 对应起来，并在刷新列表之前检查 `success`。添加操作绝不会切换用户；`switchToAddedAccount: true` 会被拒绝。重复用户和第三个用户会被拒绝；延迟的回调无法取代其发起者的全新登录。

切换仍仅限于活动登录。调用 `accountSession/switch`，传入其 `sessionId` 和目标工作区的 `accountId`。Core 会检查成员资格，停止已加载的线程，交换会话令牌，并验证新工作区的路由。切换成功后，客户端会收到针对已卸载线程的 `thread/closed` 和 `account/updated`。选择当前工作区会让其线程继续运行。

服务器在刷新时会记住所选的工作区。如果路由验证失败，在相同凭据仍为当前凭据期间，Core 会尝试恢复先前的工作区。

能够打开浏览器的客户端可以传入 `allowBrowserLogin: true`。如果工作区要求 SSO，响应会包含 `loginId` 和 `authUrl`。打开该 URL 并等待 `account/login/completed`。浏览器可以复用现有的 SSO 会话。Core 只接受针对发起请求的登录和目标工作区的回调。通过 `account/login/cancel` 取消可保留当前工作区。政府工作区需要单独登录。

普通的 `account/logout` 会退出所有登录。

Desktop 通过 `experimentalFeature/enablement/set` 为活动用户发布 `chatgpt_account_switching`。在添加第二个受管 ChatGPT 登录之前，Core 会写入原始凭据格式。活动凭据保留在根级，另一个登录放入 `other_sessions`。

显式的 false 会隐藏第二个登录。下一次桌面端登录或刷新只会写入活动凭据。独立 CLI 的刷新会保留两者。较旧的客户端可以读取活动凭据，并可能在刷新时丢弃第二个登录。API 密钥登录会替换该记录。即使禁用了切换，完全退出登录也会移除两个登录。向其他宿主导出时，只导出活动凭据。

# 模型提供方配置

用 `{}` 调用 `modelProvider/list`，可列出 OpenAI 以及在有效配置（包括要求）的 `[model_providers.<id>]` 下显式定义的提供方。

管理员可以在 `requirements.toml` 中设置 `allowed_model_providers` 来限制推理。此示例允许用户在 Company 和 OpenAI 之间选择。

```toml
allowed_model_providers = ["company", "openai"]

[model_providers.company]
name = "Company"
base_url = "https://company.example/v1"
```

当没有其他内容选择提供方时，第一个 ID 为默认值。精确的 `model_provider` 要求会固定一个允许的 ID。空列表会阻止严格启动和会话创建。省略该列表可保持现有行为。

只有内置的 `openai` 不需要受管定义。使用独立的 `[config_server]` 时，请将列表和定义一起下发。如果在本地设置列表，Codex 需要先有默认定义才能获取策略。

本地提供方定义和 `openai_base_url` 无法重定向允许的提供方。对于 ChatGPT 路由，请将任何自定义的 `chatgpt_base_url` 放入要求中。每个提供方保留自己的身份验证设置。

使用受管 `[gateway]` 时，Codex 始终将已注册的网关放在首位。当由 MDM 注册网关时，Codex 会按顺序合并 MDM 和网关有效受管要求所允许的提供方 ID，并去除重复项。省略的或空的列表不会从该来源授予额外的提供方。例如，MDM `[]` 与服务器 `["openai"]` 会同时允许 `gateway` 和 `openai`。如果两个来源都没有添加提供方，则只有 `gateway` 可用。如果即使服务器添加了提供方也要强制使用网关，请在 MDM 中固定 `model_provider = "gateway"`。

没有固定时，云端 `config.toml` 可以在已批准的提供方中设置默认值。如果用户已保存的选择不在允许列表内，Codex 会使用已注册的网关，而不更改已保存的选择。显式请求和恢复的线程仍然要求使用已批准的提供方。切换提供方后，策略获取仍通过已注册的网关进行。

客户端可以按 `settings.type === "customGateway"` 过滤完整列表。`defaultProviderId` 报告所选的默认值，即使它没有提供方表。`canChangeDefault` 会考虑必需的选择和更高优先级的覆盖。

每个条目都包含 `id`、`name`、`canEdit`、`baseUrl` 和 `settings`。共享的 `baseUrl` 包含已配置的端点覆盖，对 Bedrock 和 GCP 也是如此。如果未设置或不适合显示，则为 null。`settings.type` 字段决定提供方专属字段。

- `openai` 没有额外设置。
- `bedrock` 包含任一 Bedrock 提供方的 `profile` 和 `region`。
- `gcp` 包含 `projectId`、`location` 和 `credentialFile`。最后一个字段是服务器宿主上的路径。
- `customGateway` 包含 `auth` 对象。模式 `none` 没有其他字段。模式 `environmentVariable` 在 `envKey` 中包含变量名。模式 `externallyConfigured` 包含可为 null 的 `envKey`，表示网关表单无法完整表示该身份验证。编辑其他字段时请保留此身份验证。

设置包括继承的值，未设置的可空字段使用 null。凭据值绝不会被解析。

`canEdit` 表示至少有一个受支持的配置字段可以在活动用户层中更改。受支持的内置字段为 Bedrock 的 AWS profile/region，以及 GCP 的项目/位置/凭据文件。自定义提供方在适用时支持名称、URL 和环境变量身份验证。各次写入仍需通过验证。较低优先级的定义可以被覆盖；必需的定义是只读的。当用户配置被忽略时，两个能力均为 false。该标志并不能确定凭据是否有效，也不能确定同时选择默认提供方的设置流程是否会成功。`account/bedrock/setup` 默认选择 Mantle；传入 `providerId: "amazon-bedrock-runtime"` 可选择 Runtime。直接编辑必须使用所选提供方的配置路径。

使用 `modelProvider/config/write` 并附带带标签的 `settings` 补丁。要创建自定义网关，请发送 `type: "customGateway"`、`name` 和 `baseUrl`。省略 `providerId` 或传入 null 可分配一个 ID。要编辑现有网关，请在 `settings` 内包含其 ID。

```json
{
  "settings": {
    "type": "customGateway",
    "providerId": "team",
    "name": "New name",
    "envKey": null
  }
}
```

Bedrock 分支要求使用 `amazon-bedrock` 或 `amazon-bedrock-runtime`，并接受 `profile` 和 `region`。此补丁只更改 runtime 的区域。

```json
{
  "settings": {
    "type": "bedrock",
    "providerId": "amazon-bedrock-runtime",
    "region": "us-east-1"
  }
}
```

GCP 分支要求使用 `gcp`，并接受 `projectId`、`location` 和 `credentialFile`。此补丁清除凭据文件覆盖。

```json
{ "settings": { "type": "gcp", "providerId": "gcp", "credentialFile": null } }
```

补丁中省略的字段保留其值。将可空字段（例如 `region`）设为 `null` 会移除其用户级覆盖，因此任何继承的值都会生效。提供的名称必须是字符串。受支持的内置提供方即使不在列表中，也可以接收其首个覆盖。自定义网关可以与内置提供方共用显示名称，但会选择内置行为的名称除外（`OpenAI`、`Amazon Bedrock`、`Amazon Bedrock Runtime` 和 `Google Cloud Vertex AI`）。内置提供方 ID 仍为保留 ID。

只发送已编辑的配置字段。摘要中 `baseUrl` 为 null 可能表示端点已被脱敏。当 `settings.auth.mode` 为 `externallyConfigured` 时（包括端点内嵌凭据的情况），对 `envKey` 的写入会被拒绝。其他编辑会保留未公开的身份验证、标头、查询参数和命令，包括更改端点时。每个提供的字段都必须可写。由于自定义提供方表要求有名称，新的用户层自定义覆盖会保留继承的名称。

响应为 `{ "provider": ModelProviderSummary }`，使用与列表相同的安全摘要。没有公开的版本令牌。同一 app-server 中的提供方写入、值写入和批量写入共享配置队列：对某个字段的最后一次写入生效，同时保留省略的同级字段。应用补丁时不检查预期版本。响应概述已保存的配置。

保存不会选择默认值、进行身份验证或联系提供方。请使用设置类 RPC 进行身份验证和选择。保存 `model/list` 所使用的提供方会使其目录失效，并在下次访问时重新获取。现有线程保留其配置。

# GCP 提供方账号

实验性的 `account/gcp/setup` 方法用于配置内置的 Vertex AI 提供方。

- `projectId`（必需）— Google Cloud 项目 ID。
- `location`（可选）— 默认为 `global`。
- `credentialFile`（可选）— app-server 宿主上凭据文件的绝对路径。省略它或传入 `null` 会清除活动用户配置中已保存的路径，并使用 Application Default Credentials (ADC)，包括 `GOOGLE_APPLICATION_CREDENTIALS`。

如果活动 profile 从基础 `config.toml` 继承了 `model_providers.gcp.credential_file`，清除该 profile 自己的设置会使基础路径重新生效。设置会返回错误，且不保存更改。要使用 ADC，请从错误中指出的文件里移除继承的设置，然后重试。

设置使用所请求的项目和位置来确定 Vertex AI 端点。如果另一个配置层仍会提供 `model_providers.gcp.base_url`，或以其他方式与请求冲突，设置就会失败。一旦获得访问令牌，设置会清除活动用户配置的 `base_url` 覆盖，保存设置，并选择 GCP。它返回 `{}`。下一次 `model/list` 会重新加载目录。`account/read` 报告 `{ "account": { "type": "gcp" }, "requiresOpenaiAuth": false }`。请使用一次模型请求来验证 Vertex 模型访问权限。

凭据失败会包含 `error.data.reason`。

- `gcloudNotInstalled` — app-server 在其 PATH 中找不到 `gcloud`。
- `credentialFileInvalid` — 路径无效或文件不可读。对于默认的 `gcloud` 身份验证，设置还会检查其是否为带有非空字符串 `type` 的 JSON 对象。
- `authCommandFailed` — 令牌命令失败，包括缺少 ADC 或令牌刷新失败的情况。

对于个人登录，用户可以在 app-server 宿主上运行 `gcloud auth application-default login`，然后重试设置。

## 受管 OpenTelemetry 配置

`configRequirements/read` 公开受管 `otel` 设置。`config/read` 将这些设置应用到有效配置中，并对受管字段省略普通来源信息。与受管设置重叠的配置写入会被拒绝。

导出器标头值在有效配置、来源层、受管要求和写入覆盖元数据中都会被脱敏。运行时导出器保留原始值。

系统 `requirements.toml` 文件或 MDM 要求载荷可以设置 `otel.headers_helper` 及其可选的 `otel.headers_helper_refresh_interval_ms`。请将该辅助程序和每个应接收其标头的 OTLP HTTP 导出器放在同一要求层中。如果另一层替换了某个导出器，该导出器会使用自己配置的标头。

将受管辅助程序设为可执行文件的绝对路径，例如 `/opt/company/bin/otel-auth`。请将其安装在由管理员控制的目录中，并授予 Codex 用户执行它的权限。Codex 会直接启动该可执行文件，并以其父目录作为工作目录。相对路径会使受管要求无效。如果可执行文件缺失或无法运行，Codex 会发出警告，并暂停依赖其标头的导出，直到刷新成功。

**发布**：在策略中启用任一键之前，请先安装辅助程序，并将目标客户端升级到支持在受管要求中使用这两个键的版本。较旧的客户端即使在普通配置中支持该辅助程序，也可能在启动时拒绝这些要求。对于混合设备群，请只针对已升级的设备。

**回滚**：在降级客户端或卸载辅助程序之前，请移除两个受管键，并确认每台设备都已收到更新后的策略。

受管 span 属性和 tracestate 元数据包含在有效配置和要求读取中。非受管元数据仍可写。

Tracestate 要求会在每个成员内合并各个字段。例如，要求 `otel.tracestate.vendor.tenant` 会保留普通的 `vendor.region`。只有必需字段以及对其祖先的编辑受到保护；同级字段保留其来源并仍可写。

### 网关工作区公告

Codex 从受信任要求中注册的网关读取组织公告。

```toml
[gateway]
base_url = "https://gateway.example.com"
```

Codex 使用网关的管理 OAuth 会话读取公告，即使推理使用的是 API 密钥或其他已批准的提供方。应用网络策略必须允许 `/v1/organization-messages`。独立的 `[config_server]` 不会改变 ChatGPT 工作区头条。

对于已注册的客户端，`account/workspaceMessages/read` 包含 `gateway: { scopeId, dismissedMessageId }`；否则包含 `gateway: null`。公告仅供参考：它们绝不会阻止启动或恢复工作，包括网关缓慢或不可用时。App-server 传输绝不会提示确认公告。

请将公告渲染为文本，并允许将其关闭。用所显示的 `scopeId` 和 `messageId` 调用 `account/organizationMessages/dismiss`，可将关闭状态记录在服务器 `CODEX_HOME` 下的 `organization-message-dismissals.json` 中。这只会写入本地状态；不会上传任何内容，也不需要网关请求。共享该主目录的 Desktop 和 CLI 会共享关闭状态。不同的机器/主目录有各自的状态。作用域包括网关、工作区和已认证的员工。发布内容变更后会有新的 ID，并再次出现。本地状态缺失或损坏时，可能会再次显示当前公告。

客户端应异步加载通知，并在出错时保持工作可用。仅在主动展示此功能时轮询（例如，窗口可见时每分钟一次）。请同时部署支持该读取和关闭契约的客户端与 app-server 版本。
