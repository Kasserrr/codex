<!-- zh-mirror source=codex-rs/skills/src/assets/samples/skill-creator/references/openai_yaml.md blob=90f9e8e863dff501c0125e2ead20c1dd6c3028d5 -->

# openai.yaml 字段（完整示例 + 说明）

`agents/openai.yaml` 是一种扩展的、产品专用的配置，供机器/harness 读取，而不是供智能体读取。其他产品专用配置也可以放在 `agents/` 文件夹中。

## 完整示例

```yaml
interface:
  display_name: "Optional user-facing name"
  short_description: "Optional user-facing description"
  icon_small: "./assets/small-400px.png"
  icon_large: "./assets/large-logo.svg"
  brand_color: "#3B82F6"
  default_prompt: "Optional surrounding prompt to use the skill with"

dependencies:
  tools:
    - type: "mcp"
      value: "github"
      description: "GitHub MCP server"
      transport: "streamable_http"
      url: "https://api.githubcopilot.com/mcp/"

policy:
  allow_implicit_invocation: true
```

## 字段说明与约束

顶层约束：

- 所有字符串值都要加引号。
- 键不加引号。
- 对于 `interface.default_prompt`：根据该 skill 生成一条有用、简短（通常为 1 句话）的示例起始提示词。它必须以 `$skill-name` 的形式明确提及该 skill（例如 “使用 $skill-name-here 起草一份简洁的每周状态更新。”）。

- `interface.display_name`：面向用户的标题，显示在 UI 的 skill 列表和标签（chip）中。
- `interface.short_description`：面向用户的 UI 简短介绍（25–64 个字符），便于快速浏览。
- `interface.icon_small`：小图标资源的路径（相对于 skill 目录）。默认使用 `./assets/`，并将图标放在该 skill 的 `assets/` 文件夹中。
- `interface.icon_large`：较大 logo 资源的路径（相对于 skill 目录）。默认使用 `./assets/`，并将图标放在该 skill 的 `assets/` 文件夹中。
- `interface.brand_color`：用于 UI 强调元素（例如徽章）的十六进制颜色。
- `interface.default_prompt`：调用该 skill 时插入的默认提示词片段。
- `dependencies.tools[].type`：依赖类别。目前仅支持 `mcp`。
- `dependencies.tools[].value`：工具或依赖的标识符。
- `dependencies.tools[].description`：对该依赖的人类可读说明。
- `dependencies.tools[].transport`：`type` 为 `mcp` 时的连接类型。
- `dependencies.tools[].url`：`type` 为 `mcp` 时的 MCP 服务器 URL。
- `policy.allow_implicit_invocation`：为 false 时，默认不会将该 skill 注入模型上下文，但仍可通过 `$skill` 显式调用。默认为 true。
