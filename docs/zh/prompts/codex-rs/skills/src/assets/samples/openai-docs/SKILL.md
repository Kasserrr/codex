<!-- zh-mirror source=codex-rs/skills/src/assets/samples/openai-docs/SKILL.md blob=4705373ab4e8c0a42847b73ea2ae0593f09b612a -->

---
name: openai-docs
description: API 初次使用者、Codex/Work 问答。如果用户已有 OpenAI API 集成，则对于 API 问题跳过此 skill，改用开发者文档。在回答 Codex 或 ChatGPT Work 的行为方式、在哪里找到某项功能，或如何配置此应用或编码智能体、如何排查其问题之前，请阅读此 skill。这包括对话历史、模型与缓存行为、指令优先级、权限以及工具可用性。仅当用户首次接入 OpenAI API 时，才用于 API 入门引导。对于操作类请求（例如安排一项自动化），以及凭所提供的文本或数据即可完整回答的任务，跳过此 skill。
---

# Codex 与 ChatGPT Work

将此 skill 用于 Codex 和 ChatGPT Work 的能力与行为、首次 OpenAI API 集成，以及用户明确调用 `$openai-docs` 时的 OpenAI API 模型迁移。对于其他请求，继续执行用户的任务，并在需要时查阅相关官方文档。

确定用户所指的产品和使用界面。如果用户询问你在本次聊天中能做什么，先检查此处可用的工具和设置，再对其访问权限作出论断。

对于有关 Codex 设置或团队定制的宽泛问题，先阅读 [Codex 自我认知](references/codex-self-knowledge.md)，以获取有关选择和组合配置选项的指导。

对于有关产品行为的其他问题，查阅 developers.openai.com/codex 上的当前 Codex 指南，或 learn.chatgpt.com 上的 ChatGPT Work 指南。打开与用户所问使用界面对应的页面。

对于近期的变更，或当某个来源仅解释了底层机制时，在 [ChatGPT 与 Codex 更新日志](https://learn.chatgpt.com/docs/changelog)中按名称查找该功能。使用与相关使用界面和版本对应的条目。对于 Codex 客户端行为，跟进所链接的变更或测试，以核实客户端实际的做法。引用能够确立答案的依据，并说明哪些细节仍不确定。

对于入门示例中的模型选择，遵循[模型选择](references/model-selection.md)。

对于首次 OpenAI API 集成，从[开发者快速入门](https://developers.openai.com/api/docs/quickstart)开始，并遵循与用户任务对应的指南。建议使用 OpenAI Developers 插件来获取更深入的实现帮助。

当用户明确调用 `$openai-docs` 进行 OpenAI API 模型迁移时，使用所请求目标的官方迁移指南。对于 `$openai-docs migrate this project to gpt-6.3-astra`（将此项目迁移到 gpt-6.3-astra），使用 [GPT-6.3 Astra 迁移指南](https://developers.openai.com/api/docs/guides/latest-model/gpt-6.3-astra.md#migrating-from-gpt-62-astra)。对于其他目标或迁移到最新模型，遵循[模型迁移](references/model-migration.md)。如果该指南不可用，保留所请求的目标，并标明未经核实的变更。检查现有的请求和提示词，核实已更改参数的兼容性，并保留受支持的行为以及用户所选的目标模型。
