<!-- zh-mirror source=codex-rs/skills/src/assets/samples/openai-docs/references/upgrading-to-gpt-6-astra.md blob=a61f582e7da80ad8684c81b592912aee7113c837 -->

# 升级到 GPT-6 模型系列

当用户要求将现有的 OpenAI API 集成、仓库、提示词栈、智能体、模型路由器或模型选择器迁移到 GPT-6 Astra、GPT-6.1 Sol、GPT-6 Sol 或 GPT-6 Luna 时，在核实目标的可用性之后使用本指南。

保留明确请求的目标。对于未指定的目标，使用在线的模型选择或迁移指导，而不是假定每个工作负载都应当使用 Astra。

在更改代码之前，使用已经可调用的官方文档搜索与抓取能力，或立即使用官方域名网络搜索与抓取，检索当前在线的 GPT-6 模型指导：

https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md

对于提示词更改，还要从以下位置只阅读 `## Prompting best practices` 章节：

https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#prompting-best-practices

对于当前的模型 ID、参数、限制、定价和功能可用性，将在线文档视为权威依据。下方特定于 skill 的工作流涵盖仓库检查、范围保持和验证。其后的回退资料包含所有与提示词编写无关的指导，包括访问权限说明、示例、注意事项和 `## Migration quickstart`；完整的提示词编写章节在 `references/prompting-guide.md` 中。刷新时，保留所有指南内容，除非该内容只是特定于网站而对本 skill 没有用处，并记录任何省略之处。移除网站元数据和组件标记，同时保留其中可读的内容。将站内相对链接基于 `https://developers.openai.com` 进行解析。当仅指向章节的链接的预期目标存在于同一参考文件中时，将其保留为本地片段；对于跨文档或不存在的目标，以及明确的抓取/来源说明，使用规范的绝对 URL。

核实确切的模型、端点、服务层级和区域；如果支持情况未经核实，则报告尚未解决的要求，而不是推断其受支持。

## 核心原则

不要盲目地替换模型字符串。

首先保留每个使用点的行为、延迟等级、成本等级、推理水平、端点契约、工具语义、缓存行为和输出契约。然后进行最小的安全迁移。仅当 GPT-6 的新能力能解决某个经过度量的问题，或用户明确要求时，才采用它们。

显式设置受支持的推理强度，以保留源模型的实际生效行为；核实被省略的默认值，而不是猜测。

## 迁移方式

在编辑之前对每个使用点进行分类：

1. `simple Astra migration`（简单 Astra 迁移）
   - 只有一处旗舰模型使用。
   - 可以保留相同的端点和请求结构。
   - 推理强度是显式的，或其旧的实际生效值是已知的。
   - 缓存、视觉、文件、工具或解析器行为都不需要更改实现。
2. `tier-aware family migration`（感知层级的系列迁移）
   - 仓库暴露了多个模型角色、模型选项、回退模型、路由器、定价数据或能力元数据。
   - 将每个角色映射到经核实的合适目标，而不是把一切都替换为 Astra。
3. `compatibility migration`（兼容性迁移）
   - 安全的迁移需要更改参数、端点、缓存、状态、工具循环或多模态细节级别。
   - 仅当实现工作在用户所请求的范围之内时，才进行这些更改。否则，报告确切的阻碍和最小的后续工作。
4. `prompt migration`（提示词迁移）
   - API 结构可以保留，但有代表性的轨迹显示出特定于提示词的回归。
   - 针对该失败进行外科手术式的提示词编辑；不要整体重写可正常工作的提示词栈。
   - 当任务是更新提示词编写指导时，只编辑直接相关的提示词载体。不要修改运行时请求代码、模型 schema 或测试，除非提示词更改需要这样做。
5. `optional feature adoption`（采用可选功能）
   - 有意添加 Pro 模式、持久化推理、显式缓存、Programmatic Tool Calling 或多智能体行为。
   - 将其与基线迁移分开，以便能够度量其效果。
6. `leave unchanged`（保持不变）
   - 历史示例、有关旧模型的文档、快照、测试夹具、评测基线、比较代码、有意固定的回退模型、不受支持的提供方，或含义不明确的使用。

当意图不明确时，优先让某处使用保持不变并将其列出以供确认，而不是悄悄改变其角色。

## 编辑前先清点

搜索的内容不要仅限于字面上的模型 ID。清点：

- 模型字符串、别名、环境变量、CLI 标志、配置默认值和部署设置；
- 对 Responses、Chat Completions、Batch 或提供方适配器的 SDK 调用；
- 推理设置、token 预算、采样设置和延迟超时；
- 函数工具、托管工具、结构化输出、响应解析器和重放逻辑；
- 与每处使用相关联的 system、developer、user 和工具说明提示词；
- 路由器、回退模型、模型允许列表、枚举、正则表达式、校验 schema 和能力映射；
- 模型选择器 UI、显示标签、描述、上下文限制、定价元数据和提供方目录；
- 提示词缓存键、保留选项、稳定前缀的构造和缓存指标；
- 图像、PDF、文件、OCR 和 computer-use 输入；
- 测试、测试夹具、快照、评测、分析标签、计费表和文档。

更改默认模型时，搜索每一处生效的默认值所在位置：运行时配置、环境/配置文件、设置文档、测试、CLI 默认值和部署示例。将它们一并更新。

对于每个使用点，记录：

- 源模型以及它看起来被使用的原因；
- 端点和 SDK/客户端接口；
- 提示词载体；
- 实际生效的推理强度，包括默认值；
- 延迟、成本、上下文和质量方面的角色；
- 工具、结构化输出、缓存、状态重放和多模态输入；
- 下游解析器或用户可见的契约；
- 迁移类别和验证计划。

## 结构化输出、解析器和工具契约

保持输出契约明确：

- 保留 JSON schema、必需字段、枚举、拒绝处理和解析器预期；
- 保留工具名称、参数 schema、调用 ID 和重试行为；
- 当下游使用方需要时，保留引用、证据字段或原生产物；
- 验证最终答案仍然满足契约，而不仅仅是某次工具调用成功。

不要通过削弱 schema、删除必需的行为、移除路由、去掉工具或更改业务逻辑来修复失败的迁移，除非用户明确要求进行该产品变更。

## 提示词迁移判断

在模型和 API 基线可以正常工作之后，先运行有代表性的轨迹，再编辑提示词。针对经过度量的失败、有文档记载的迁移要求或明确的用户请求来更改提示词。需要更改提示词时，阅读 `references/prompting-guide.md` 以获取确切的权威提示词编写章节。

## 升级工作流

1. 抓取当前在线的 GPT-6 文档。仅当需要更改提示词时，才抓取“提示词编写最佳实践”章节。
2. 清点每个使用点及其相邻的提示词、配置、注册表、解析器和测试相关部分。
3. 按角色和迁移类别对每处使用进行分类。
4. 根据现有工作负载的角色，选择经核实可用的目标。不要仅仅因为某个模型出现在此回退资料中就推断其可用。
5. 在受支持时，显式保留旧的实际生效推理强度；对于不受支持的设置，遵循权威的迁移指导。
6. 执行兼容性关卡检查：
   - 端点和 SDK 支持；
   - Chat Completions 加函数工具；
   - 缓存拓扑和缓存字段；
   - 上下文长度和长上下文成本；
   - 图像、PDF 和文件的细节级别；
   - 结构化输出和解析器；
   - Responses 状态重放和工具续接；
   - 混合模型路由和不受支持的新字段。
7. 应用最小的安全的模型、配置、注册表和提示词更改。
8. 不要添加可选的 Pro、持久化推理、PTC、显式缓存、异步工具或多智能体行为，除非有此需要且可度量。
9. 运行现有测试和有代表性的评测。
10. 分别报告已更改、未更改、受阻和需要确认的使用点。

## 验证矩阵

优先进行受控比较：

1. 旧模型 + 旧提示词 + 旧设置；
2. GPT-6 目标 + 相同提示词 + 保留的实际生效推理强度；
3. GPT-6 目标 + 经过度量的失败所要求的最小提示词或 API 修复；
4. 可选功能处理组，与基线隔离。

度量对该工作流重要的内容：

- 任务成功率和用户可见的质量；
- 结构化输出的有效性和解析器成功率；
- 工具选择、工具参数、重试、循环次数和完成率；
- TTFT、端到端延迟、超时率和并发行为；
- 输入、输出、推理、已缓存和缓存写入的 token；
- 每个成功任务的总成本；
- 长上下文、压缩和重放行为；
- 图像/PDF 的 token 用量以及视觉/OCR 准确性；
- 完整性、行为的保留、引用和验证证据。

对于模型路由器和选择器，针对每个预期角色至少测试一个有代表性的工作负载，对照其质量、延迟和成本要求。

## 必需的最终报告

返回：

- `Current usage inventory`（当前使用清单）：每个模型使用点、端点、角色、提示词载体和旧的实际生效推理强度。
- `Target mapping`（目标映射）：所请求的或解析得到的确切模型、未更改或需要确认，并附上原因以及任何可用性或兼容性阻碍。
- `Changes made`（所作更改）：模型字符串、推理设置、提示词、注册表、元数据、测试和 API 结构更改。
- `Compatibility checks`（兼容性检查）：Chat Completions/工具、缓存、状态重放、多模态细节级别、上下文/成本、schema 和混合模型路由。
- `Prompt changes`（提示词更改）：每一处外科手术式编辑及其所针对的失败模式。
- `Validation`（验证）：命令、评测、轨迹、前后度量结果和剩余缺口。
- `Unchanged sites`（未更改的使用点）：历史性的、已固定的、含义不明确的或有意特定于角色的使用。
- `Blockers and open questions`（阻碍与未决问题）：确切的问题、为什么猜测是不安全的，以及最小的下一步。

绝不要仅仅因为模型字符串已更改就说迁移已完成。只有当受影响的行为和契约已得到验证，或剩余缺口已明确说明时，迁移才算完成。

根据你的任务所需的推理能力、速度和成本来选择 GPT-6 模型。

- [GPT-6 Astra](https://developers.openai.com/api/docs/models/gpt-6-astra)

  **最高智能**

  适用于要求最高的推理、编码和专业工作。

- [GPT-6.1 Sol](https://developers.openai.com/api/docs/models/gpt-6.1-sol)

  **速度、成本与智能的平衡**

  以更低的成本为复杂工作提供接近 Astra 的性能。

- [GPT-6 Luna](https://developers.openai.com/api/docs/models/gpt-6-luna)

  **速度最快且最具成本效益**

  在目标集中的大批量任务上表现强劲。

要开始使用，在 [Responses API](https://developers.openai.com/api/docs/guides/migrate-to-responses) 请求中设置 `model`。如果你已经在使用 [`gpt-6-sol`](https://developers.openai.com/api/docs/models/gpt-6-sol)，请在切换到 GPT-6.1 Sol 之前查看[迁移指导](#migration-quickstart)。

### GPT-6 Astra

GPT-6 Astra 是我们迄今最智能的模型，在计算机使用、浏览、软件工程、科学和专业工作方面具有最先进的性能。它可以跨代码、浏览器和专业软件执行多步骤工作流。在[多项评测](https://openai.com/index/gpt-6-astra/)中，Astra 使用少得多的输出 token 取得了更强的结果。尽管其每 token 定价更高，但其估算的单任务 API 成本低于早期模型。

GPT-6 Astra 也是我们迄今对齐程度最高的模型。它擅长谨慎行事、尊重任务边界并进行透明的沟通。当指令留有解读空间时，它会利用已有的上下文填补常规性的空白，并在答案可能改变结果时提出有针对性的问题。它会纳入新的需求，在被要求时改变方向，并在回答旁支问题时不丢失对更大任务的把握。

所有 GPT-6 Astra 用户还可以使用 [Fast 模式](https://developers.openai.com/api/docs/guides/fast-mode)和全新的 [Ultrafast 模式](https://developers.openai.com/api/docs/guides/ultrafast-mode)，以获得我们最快的 API 速度。

### GPT-6.1 Sol

当你希望以更低的成本获得接近 Astra 的性能时，将 GPT-6.1 Sol 用于复杂编码、计算机使用和专业工作。在你的任务上将其与 Astra 进行比较，以评估质量与成本之间的权衡。

将 `reasoning.effort` 设为 `low`、`medium`（默认）、`high`、`xhigh` 或 `max`。使用 Responses API 进行工具调用。Chat Completions 支持不带工具的请求。不支持 `none` 和 `minimal` 推理强度。

有关规格、定价和可用性，请参阅[模型页面](https://developers.openai.com/api/docs/models/gpt-6.1-sol)；有关选择模型的指导，请参阅[模型选择](https://developers.openai.com/api/docs/guides/model-selection#when-to-consider-gpt-61-sol)。

## 新增内容

- **异步工具调用**：在你的应用运行某个工具时，GPT-6 可以继续推理、调用其他工具，或回答请求中相互独立的部分。在函数工具或自定义工具上设置 `async: true`，并在结果就绪时使用原始的 `call_id` 返回结果。你的应用仍然负责执行工具并管理待处理的工作。有关基本用法和由开发者定义的等待工具模式，请参阅[异步工具调用](https://developers.openai.com/api/docs/guides/async-tool-calling)。
- **回合中引导**：在 GPT-6 工作时发送额外的用户指令，例如纠正或需求变更。通过 WebSocket 连接，Responses API 会保留已完成的工作，并在续接中纳入该更新。有关事件流程和工具结果的处理，请参阅[回合中引导](https://developers.openai.com/api/docs/guides/steering)。
- **在对话中途更改推理强度并保留缓存**：添加一个 `configuration_update` 输入条目，即可为困难的工作提高推理强度，或为常规的后续工作降低推理强度，而无需重写原始的提示词前缀。更新后的推理强度会一直生效，直到另一个 `configuration_update` 输入条目将其覆盖。有关示例和兼容性，请参阅[在对话中途更改推理强度](https://developers.openai.com/api/docs/guides/reasoning#change-reasoning-mid-conversation)。
- **失准监控**：作为我们针对 GPT-6 Astra [加强的安全保障措施](https://openai.com/index/path-to-astra/)的一部分，我们的系统会异步监控失准（misalignment）情况，并在必要时触发警报。有关更多信息，请参阅[失准监控](https://developers.openai.com/api/docs/guides/safety-checks/misalignment-monitoring)。

GPT-6 还支持 GPT-5.6 已有的 API 能力，包括[计算机使用](https://developers.openai.com/api/docs/guides/tools-computer-use)、[Structured Outputs](https://developers.openai.com/api/docs/guides/structured-outputs)、[流式传输](https://developers.openai.com/api/docs/guides/streaming-responses)、[Programmatic Tool Calling](https://developers.openai.com/api/docs/guides/tools-programmatic-tool-calling)、[多智能体编排](https://developers.openai.com/api/docs/guides/responses-multi-agent)、[提示词缓存](https://developers.openai.com/api/docs/guides/prompt-caching)、[持久化推理](https://developers.openai.com/api/docs/guides/reasoning#preserve-reasoning-across-calls)、[压缩](https://developers.openai.com/api/docs/guides/compaction)和 [pro 模式](https://developers.openai.com/api/docs/guides/reasoning#reasoning-mode)。

## 限制

- GPT-6 Astra 和 GPT-6.1 Sol 不支持 `none` 推理强度；GPT-6 Sol 和 GPT-6 Luna 支持。
- 对于 GPT-6 Astra、GPT-6 Sol 或 GPT-6 Luna，Fast 模式不可与欧盟数据驻留一起使用。[Ultrafast 模式](https://developers.openai.com/api/docs/guides/ultrafast-mode)仅支持美国数据驻留和全球处理。它不支持欧盟或其他非美国的区域处理端点。请参阅[数据驻留适用资格](https://developers.openai.com/api/docs/guides/your-data#which-models-and-features-are-eligible-for-data-residency)。

## 迁移快速入门

### 使用 Codex 迁移

Codex 可以借助 [OpenAI Docs skill](https://github.com/openai/codex/tree/main/codex-rs/skills/src/assets/samples/openai-docs) 应用本指南中建议的更改。

```text
$openai-docs 将此项目迁移到 GPT-6 模型系列
```

要在其他编码智能体中使用此 skill，请从 [Codex 仓库](https://github.com/openai/codex/tree/main/codex-rs/skills/src/assets/samples/openai-docs)下载。

### 更新 API 和模型参数

将 `model` 设为 `gpt-6-astra`、`gpt-6.1-sol` 或 `gpt-6-luna`，然后检查以下各项：

- **推理强度**：在受支持的情况下，保留你当前实际生效的[推理强度](https://developers.openai.com/api/docs/guides/reasoning#reasoning-effort)。GPT-6 Astra 和 GPT-6.1 Sol 不支持 `none`；请改用 `low`。GPT-6 Sol 和 GPT-6 Luna 支持 `none`。如果你现有的请求使用 `minimal`，请从 `low` 开始，并在有代表性的任务上比较结果。在 Responses 中使用 `reasoning.effort`，或在 Chat Completions 中使用 `reasoning_effort`。
- **工具调用**：使用 [Responses API](https://developers.openai.com/api/docs/guides/migrate-to-responses#migrating-from-chat-completions)。GPT-6 Astra 和 GPT-6.1 Sol 支持 Chat Completions，但工具调用需要使用 Responses。GPT-6 Sol 和 GPT-6 Luna 仅在 `reasoning_effort: "none"` 时才支持在 Chat Completions 中进行函数调用。如需在使用工具时进行推理，请使用 Responses。
- **不受支持的参数**：当推理强度不是 `none` 时，移除 `temperature`、`top_p` 和 `top_logprobs`。对于 Chat Completions，还要移除 `logprobs`。对于 Responses，从 `include` 中移除 `message.output_text.logprobs`。
- **数据驻留**：对于 GPT-6 Astra、GPT-6 Sol 或 GPT-6 Luna，Fast 模式不可与欧盟数据驻留一起使用。[Ultrafast 模式](https://developers.openai.com/api/docs/guides/ultrafast-mode)仅支持美国数据驻留和全球处理。它不支持欧盟或其他非美国的区域处理端点。GPT-6 Astra 的 Fast 模式不包含延迟 SLA。请参阅 [Fast 模式兼容性](https://developers.openai.com/api/docs/guides/fast-mode#is-fast-mode-compatible-with-data-residency-zero-data-retention-and-a-baa)。
- **更改推理强度**：如果你的应用在不同响应之间更改推理强度，请在标准的单智能体请求中使用 `configuration_update` 条目。保持请求级别的 `reasoning.effort` 不变，以保留提示词前缀用于缓存。在采用此功能之前，请查看[兼容性限制](https://developers.openai.com/api/docs/guides/reasoning#change-reasoning-mid-conversation)。
- **提示词缓存**：从 GPT-5.5 或更早版本迁移时，将 `prompt_cache_retention` 替换为 `prompt_cache_options.ttl`，并将其设为 `"30m"`。查看[提示词缓存的变更](https://developers.openai.com/api/docs/guides/prompt-caching#summary-of-model-differences)，包括缓存边界和缓存写入计费。
- **不必要的审批暂停**：如果你遇到模型在继续之前不断请求批准的问题，请使用[主动性与贯彻执行指导](https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#initiative-and-follow-through)来提示其更自主地执行。有关指令遵循、写作风格、子智能体委派和测试的指导，请参阅[提示词编写最佳实践](https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#prompting-best-practices)的其余部分。
