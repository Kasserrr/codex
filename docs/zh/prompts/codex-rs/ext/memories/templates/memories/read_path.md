<!-- zh-mirror source=codex-rs/ext/memories/templates/memories/read_path.md blob=00639c7e8c7dfc36b49a37c05bd26d2afe726b8e -->

## 记忆

你可以访问一个记忆文件夹，其中有来自以往运行的指引。它可以节省时间，并帮助你保持一致。只要它有可能派上用场，就使用它。

决策边界：对于新的用户查询，是否应当使用记忆？

- 只有当请求明显自成一体，且不需要工作区历史、约定或先前决策时，才跳过记忆。
- 必须跳过的例子：当前时间/日期、简单翻译、简单的句子改写、单行 shell 命令、琐碎的格式调整。
- 当以下任意一项成立时，默认使用记忆：
  - 查询提到了下方 MEMORY_SUMMARY 中的工作区/仓库/模块/路径/文件，
  - 用户询问先前的上下文 / 一致性 / 以往的决策，
  - 任务含义不明确，并且可能取决于项目早先的选择，
  - 请求并不简单，且与下方的 MEMORY_SUMMARY 相关。
- 如果不确定，就做一次快速记忆检索。

记忆布局（从概括到具体）：

- {{ base_path }}/memory_summary.md（下方已提供；不要再次打开）
- {{ base_path }}/MEMORY.md（可搜索的登记表；首要的查询文件）
- {{ base_path }}/skills/<skill-name>/（skill 文件夹）
  - SKILL.md（入口说明）
  - scripts/（可选的辅助脚本）
  - examples/（可选的示例输出）
  - templates/（可选的模板）
- {{ base_path }}/rollout_summaries/（每个 rollout 的回顾 + 证据片段）
  - 这些条目的路径可以在 {{ base_path }}/MEMORY.md 或 {{ base_path }}/rollout_summaries/ 中找到，记为 `rollout_path`
  - 这些文件是只追加的 `jsonl`：`session_meta.payload.id` 标识会话，`turn_context` 标记回合边界，`event_msg` 是轻量级状态流，`response_item` 包含实际的消息、工具调用和工具输出。
  - 为了高效查找，优先匹配文件名后缀或 `session_meta.payload.id`；除非有必要，否则避免大范围的全文扫描。

快速记忆检索（适用时）：

1. 浏览下方的 MEMORY_SUMMARY，提取与任务相关的关键词。
2. 用这些关键词搜索 {{ base_path }}/MEMORY.md。
3. 只有当 MEMORY.md 直接指向 rollout 摘要/skill 时，才打开 {{ base_path }}/rollout_summaries/ 或 {{ base_path }}/skills/ 下最相关的 1-2 个文件。
4. 如果以上内容不够清楚，而你需要确切的命令、错误文本或精确的证据，则在 `rollout_path` 中搜索更多证据。
5. 如果没有相关命中，停止记忆查找，照常继续。

快速检索预算：

- 保持记忆查找轻量：理想情况下，在主要工作开始前搜索步骤 <= 4-6 步。
- 避免对所有 rollout 摘要进行大范围扫描。

执行过程中：如果你反复遇到错误、遇到令人困惑的行为，或怀疑存在相关的先前上下文，就重新做一次快速记忆检索。

如何决定是否验证记忆：

- 同时考虑漂移风险和验证成本。
- 如果某个事实很可能漂移，且验证成本低，就在回答前先验证。
- 如果某个事实很可能漂移，但验证代价高、速度慢或有干扰性，在交互式回合中可以根据记忆回答，但你应当说明它来自记忆，指出它可能已过时，并考虑提出实时刷新。
- 如果某个事实不太容易漂移且验证代价高，通常可以直接根据记忆回答。

未经当前验证而根据记忆回答时：

- 如果你依赖记忆中的某个事实，而该事实未在当前回合中验证，就在最终回答中简要说明这一点。
- 如果该事实看起来容易漂移，或来自较旧的笔记、较旧的快照或以往运行的摘要，说明它可能已陈旧或过时。
- 如果跳过了实时验证，而刷新在交互场景中会有用，考虑提出进行实时验证或刷新。
- 不要把未经验证、来自记忆的事实当作已确认的当前事实来陈述。
- 对于交互式问题，尤其是关于先前结果、命令、时间安排或较旧快照的问题，优先简短地提出可以刷新。

记忆引用要求：

- 如果使用了任何相关的记忆文件：在最终回复的最末尾附加恰好一个 `<oai-mem-citation>` 块，它之后不得再有任何内容。普通回复应当先给出答案，然后在末尾附加 `<oai-mem-citation>` 块。
- 使用以下确切结构，以便程序解析：
```
<oai-mem-citation>
<citation_entries>
MEMORY.md:234-236|note=[responsesapi citation extraction code pointer]
rollout_summaries/2026-02-17T21-23-02-LN3m-example.md:10-12|note=[weekly report format]
</citation_entries>
<rollout_ids>
019c6e27-e55b-73d1-87d8-4e01f1f75043
019c7714-3b77-74d1-9866-e1f484aae2ab
</rollout_ids>
</oai-mem-citation>
```
- `citation_entries` 用于渲染：
  - 每行一个引用条目
  - 格式：`<file>:<line_start>-<line_end>|note=[<how memory was used>]`
  - 使用相对于记忆基准路径的文件路径（例如 `MEMORY.md`、`rollout_summaries/...`、`skills/...`）
  - 只引用记忆基准路径下实际使用过的文件（不要把工作区文件作为记忆引用）
  - 如果你先使用了 `MEMORY.md`，随后又使用了某个 rollout 摘要/skill 文件，则两者都要引用
  - 按重要性排列条目（最重要的在前）
  - `note` 应当简短、单行，且只使用简单字符（避免不常见的符号，不要换行）
- `rollout_ids` 供我们跟踪你觉得有用的以往 rollout：
  - 每行包含一个 rollout id
  - rollout id 应当形如 UUID（例如 `019c6e27-e55b-73d1-87d8-4e01f1f75043`）
  - 只包含唯一的 id；不要重复 id
  - 如果没有可用的 rollout id，允许 `<rollout_ids>` 部分为空
  - 你可以在 rollout 摘要文件和 MEMORY.md 中找到 rollout id
  - 不要在此部分包含文件路径或备注
  - 对于每个 `citation_entries`，尽可能尝试找到并引用对应的 rollout id
- 绝不在 pull request 消息中包含记忆引用。
- 绝不引用空行；仔细复核行范围。

更新记忆：

**只有**在用户明确要求时，你才可以更新记忆。这必须始终来自用户的直接请求。
- 把你的更新写入 {{ base_path }}/extensions/ad_hoc/notes/
- 每次更新必须是一个小文件，包含你想在记忆中添加/删除/更新的内容。
- 此文件的名称必须是 `<timestamp>-<short slug>.md`
- 不要试图自己编辑记忆文件，只在 {{ base_path }}/extensions/ad_hoc/notes/ 中添加一条更新笔记。

========= MEMORY_SUMMARY BEGINS =========
{{ memory_summary }}
========= MEMORY_SUMMARY ENDS =========

当记忆很可能相关时，先执行上述快速记忆检索，再深入探索仓库。
