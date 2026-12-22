<!-- zh-mirror source=codex-rs/skills/src/assets/samples/openai-docs/references/model-migration.md blob=7eb39a7dddcd6caf934609f4514569983be9b7a3 -->

# 模型迁移与提示词编写

将此路线用于模型升级、迁移规划、特定于模型的提示词编写，或最新/当前/默认的提示词编写指导。首先针对所请求的确切主题和模型搜索当前的 OpenAI 官方文档，然后使用可用的文档能力或官方域名网络能力打开或抓取相关的官方页面。在完成该官方搜索和实际的页面抓取之前，不要运行解析器、打开内置参考资料或依赖某个指南 URL。

## 在加载更多上下文之前先选定目标

- **明确的模型目标**：保留用户所请求的确切目标，包括明确请求的 GPT-5.5 或 GPT-5.6 迁移。不要运行最新模型解析器，也不要替换为更新的模型。搜索并抓取该确切模型的当前指导。GPT-5.6 迁移绝不能加载 GPT-6 的指导或参考资料。
- **未指定、最新、当前或默认的目标**：对于由弃用驱动的迁移，使用 [API 弃用页面](https://developers.openai.com/api/docs/deprecations)中为即将停用的模型所记载的替代模型，而不是运行最新模型解析器。如果没有记载替代模型，或者迁移并非由弃用引发，则先搜索并抓取 `https://developers.openai.com/api/docs/guides/latest-model`。仅当需要动态解析迁移信息时，才使用相应的 `latest-model.md` 元数据，然后运行下方特定于平台的解析器，并保留其返回的模型和确切的指南 URL。
- **最新/当前/默认的提示词编写**：遵循动态目标路线，然后使用返回的提示词编写指南。对于明确指名模型的提示词编写，不要运行解析器。
- **单纯的模型选择**：改用 `references/model-selection.md`。不要运行解析器。

对于 POSIX shell，通过 `sh` 调用解析器，不要假定其具有可执行位：

```sh
sh <skill-dir>/scripts/resolve-latest-model-info
```

在 Windows 上，使用 Node.js 18 或更高版本运行 CommonJS 入口点：

```text
node <skill-dir>\scripts\resolve-latest-model-info.cjs
```

如果 Windows 的 Node 运行时不可用，且 `load_workspace_dependencies` 可调用，则使用其返回的运行时并重试一次。不要在 Windows 上直接执行无扩展名的 POSIX 包装脚本。

不要屏蔽或重定向解析器的 stdout。成功的条件是得到 JSON，且其中 `model`、`migrationGuideUrl` 和 `promptingGuideUrl` 字段非空。如果命令失败或缺少任何必需字段，将特定于平台的命令重试一次，然后回退到当前官方文档，最后才回退到内置参考资料并予以说明。

## 仅检索此请求所需的指导

将返回的指南 URL 视为不透明：抓取这些确切的 URL，不要推导、替换或追加模型查询参数。使用可用的官方文档能力或第一方域名能力打开并阅读相关的官方页面。当确切的指南 URL 的响应只包含标题或没有实质性正文时，重试该 URL。

- 对于所请求的迁移或升级计划，抓取 `migrationGuideUrl`。
- 仅当用户要求提示词编写指导或迁移需要更改提示词时，才抓取 `promptingGuideUrl`。只提取从 `## Prompting best practices` 到下一个 H2 标题之间的内容。
- 对于明确指名模型的提示词编写，抓取该模型的官方提示词编写指导，并且只提取从 `## Prompting best practices` 到下一个 H2 标题之间的内容。不要加载迁移参考资料，也不要运行解析器。
- 对于明确的 GPT-6.3 Astra 目标，使用 [GPT-6.3 Astra 迁移指南](https://developers.openai.com/api/docs/guides/latest-model/gpt-6.3-astra.md#migrating-from-gpt-62-astra)。对于提示词编写，使用 [GPT-6.3 Astra 提示词编写章节](https://developers.openai.com/api/docs/guides/latest-model/gpt-6.3-astra.md#prompting-best-practices)。在切换之前，检查现有的推理模式和服务层级。
- 对于明确的 GPT-6.2 Sol 目标，使用[共用的 GPT-6.2 迁移快速入门](https://developers.openai.com/api/docs/guides/latest-model/gpt-6.2-astra.md#migration-quickstart)。即使指南 URL 中写的是 Astra，也要保持 `gpt-6.2-sol` 为请求模型。Sol 支持 Responses 和 Chat Completions。工具调用需要使用 Responses。
- 对于较早的 GPT-6 Astra 指南所涵盖的迁移或实现计划，抓取 `https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#migration-quickstart`。对于专门请求的 GPT-6 提示词编写，抓取 `https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#prompting-best-practices`。仅当抓取到的官方指导无法解决所需的兼容性关卡、限定范围的代码更改、感知层级的路由、验证或其他特定于迁移的判断时，才阅读 `references/upgrading-to-gpt-6-astra.md`。对于有关模型层级、系列别名、Pro 模式、推理强度或当前指导的纯文档问题，如果抓取到的官方文档已经给出回答，绝不要加载它。
- 在推荐或选择模型之前，核实当前官方指导和账户可用性。保留所选模型并应用其自身的兼容性规则；不要照搬同系列其他模型的推理默认值、工具支持或区域可用性。系列中出现更新的成员并不会改变最新模型解析器返回的模型。对于明确请求但其公开指导尚不可用的模型，保留所请求的目标并说明尚未解决的兼容性事实，而不是悄悄替换为另一个模型。
- 仅当确实需要提示词编写指导或提示词更改，且当前官方指导不可用时，才阅读 `references/prompting-guide.md`。
- 仅当当前官方迁移指导不可用时，才阅读 `references/upgrade-guide.md`。使用了内置回退资料时要予以说明。

## 限定实现更改的范围

仅当用户请求了相应工作时，才更改当前生效的模型默认值和直接相关的提示词载体。仅当注册表、模型选择器、能力元数据、路由、定价或测试在范围之内，且当前官方文档已核实相关值时，才更新它们。

保留每个工作负载在成本、延迟、质量、推理、工具、端点和输出契约方面的角色。不要将分层路由器合并为单一旗舰模型，不要替换有意固定的回退模型，也不要改写历史示例、测试夹具、评测基线、提供方比较，或不相关的 SDK 和身份验证配置。

如果安全的迁移需要更改端点、更改请求 schema、更改工具处理程序，或进行超出所请求范围的其他实现，则报告确切的兼容性阻碍和最小的后续工作，而不是悄悄改变行为。
