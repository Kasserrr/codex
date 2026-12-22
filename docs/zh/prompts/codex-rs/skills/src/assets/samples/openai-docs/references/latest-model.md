<!-- zh-mirror source=codex-rs/skills/src/assets/samples/openai-docs/references/latest-model.md blob=01239a7cb19cb35ced0065dc4cf83da4f5637586 -->

# 最新模型回退资料

这是一份精简的、非权威的回退资料，不能作为当前可用性、价格、别名或默认值的来源。首先在 `https://developers.openai.com/api/docs/guides/latest-model` 以及相关的官方模型页面搜索并抓取当前的官方模型指导。如果此快照已经过时，以抓取到的官方文档为准。凡使用了此回退资料，都要予以说明。

## 来源中的模型描述

| 模型 ID | 官方来源描述 |
| --- | --- |
| `gpt-6.3-astra` | 复杂编码、视觉设计和专业工作。 |
| `gpt-6.2-sol` | 日常编码和智能体工作流。 |
| `gpt-6.1-terra` | 用于延迟敏感型 API 示例的 Mini 模型。 |
| `gpt-6-luna` | 用于目标集中的大批量任务的 Nano 模型。 |

旧版 Chat Completions 函数工具示例使用 `gpt-5.6-terra`。

当账户具有访问权限时，Codex CLI 示例使用 `gpt-6.2-sol`。与 IDE 扩展共用的配置示例使用 `gpt-6.1-sol`。针对用户的使用界面，查看[各套餐的 Codex 可用性](https://developers.openai.com/codex/pricing#feature-availability)。

在描述 GPT-6 Pro 的模型 ID、推理模式、请求参数或账户可用性之前，先对照当前的官方 Responses 文档和模型文档进行核实；不要编造单独的 `gpt-6-pro` 模型 slug。
