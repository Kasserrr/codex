<!-- zh-mirror source=codex-rs/skills/src/assets/samples/openai-docs/references/upgrade-guide.md blob=ef6ad89d02dfef4bddeb5a8a70f361dca61a4c97 -->

# 模型升级指导

仅当无法抓取在线迁移指南时，才将此文件用作内置的路由回退资料。

对于升级到最新、当前、默认或未指定模型的情况：

1. 遵循 `references/model-migration.md` 中特定于平台的解析器说明。
2. 严格按原样抓取返回的 `migrationGuideUrl`；仅当需要提示词编写指导或提示词更改时，才抓取 `promptingGuideUrl`。
3. 将在线指南视为权威依据。
4. 如果远程检索失败，说明正在使用内置回退指导。

对于明确的 GPT-6.3 Astra 目标，使用 [GPT-6.3 Astra 迁移指南](https://developers.openai.com/api/docs/guides/latest-model/gpt-6.3-astra.md#migrating-from-gpt-62-astra)。从 GPT-6.2 Astra 迁移时，如果 `reasoning.mode` 为 `pro`，则将其移除。如果想要 Fast 模式，将 `service_tier: "ultrafast"` 替换为 `"fast"`，或省略该字段以使用项目默认值。保留受支持的推理强度。如果无法核实兼容性，说明使用了此回退资料，并推迟未经核实的编辑。

对于 GPT-6 Astra 指南中有相应指导的、另一个明确请求的 GPT-6 模型：

1. 保留用户的明确目标；不要运行最新模型解析器。
2. 抓取在线的 GPT-6 模型指导：

   https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md

3. 核实该确切目标的当前官方模型页面和兼容性规则；系列示例并不能证明每个同系列模型都受支持。如果无法核实可用性或兼容性，保留所请求的目标并报告阻碍，而不是替换模型或实施未经核实的迁移。
4. 仅对于尚未解决的、特定于 skill 的迁移判断，才阅读 `references/upgrading-to-gpt-6-astra.md`。
5. 仅当需要更改提示词时，才阅读 `references/prompting-guide.md`。

对于另一个明确的模型目标，保留该目标并抓取其当前官方指导。不要沿用其他模型的默认值、API 结构或兼容性规则，包括不要将仅适用于 Astra 的限制用于 Sol 或 Luna。
