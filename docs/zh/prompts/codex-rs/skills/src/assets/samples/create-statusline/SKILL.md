<!-- zh-mirror source=codex-rs/skills/src/assets/samples/create-statusline/SKILL.md blob=829bdd5a35a7e196de81bae7a9265936c8612eb8 -->

---
name: create-statusline
description: 为 Codex CLI 构建并启用自定义 MCP 状态行。当有人想要一个在终端页脚中显示信息的提供方时使用。
---

帮助用户选择要显示的内容。如果现有的 stdio MCP 服务器已经拥有相关数据，并且已在全局配置或由已安装的插件提供，则复用它。对于新的提供方，复制 [Python 起始模板](assets/statusline.py)并编辑 `render`。此 skill 附带的 [TypeScript 参考](references/statusline.d.ts)描述了快照和 UI 树。如果这些文件与你的工作区不在同一台机器上，则使用下文的协议在工作区中编写提供方。

### 公布页脚

在 `tools/list` 中，为每个工具公布恰好一个有效的状态行入口点。使用稳定的服务器名称和工具名称，以便保存所选项。设置 `_meta["openai/ui"].entrypoints`，使其包含 `{"type":"statusline","resourceUri":"ui://my-statusline/footer"}`。工具的标题即为选择器中的标签。

### 可用的 UI 元素

`row`、`col` 和 `box` 必须设置 `gap`。`gap` 和可选的 `rowGap` 都接受从 0 到 2^53 − 1 的整数。相邻的字符串构成一个条目，因此 `["Sun", "day"]` 渲染为 `Sunday`。对于需要间隔的字段，使用单独的 `text` 元素。

- `col`：垂直堆叠条目，条目之间有 `gap` 个空行。
- `row`：以 `gap` 列分隔条目。使用 `justify` 在每一行上定位条目。使用 `wrap: "wrap"` 时，相同的间隔会在条目的各行之间添加空行。设置 `rowGap: 0` 可实现紧凑换行。条目内部的文本换行不会添加间隔。
- `box`：使用可选的 `direction` 在运行时选择轴，其默认值为 `col`。使用 `direction: "row"` 时，box 接受 row 的 props。
- `spacer`：在一行的字段之间放置 `{"type":"spacer"}`，将后面的字段推到右侧。每个换行后的行上的 spacer 平分该行的剩余宽度，且两侧都有水平间隔。在按内容确定高度的列中，spacer 占据一个位置，并带有通常的间隔。
- `text`：对带样式的文本进行分组。设置 `preserveWhitespace: true` 可在带样式的子元素之间保留缩进、重复空格和制表符。将 `maxLines` 设置为从 1 到 2^53 − 1 的整数，可限制换行后的文本块。存在隐藏行时，可见块以不带链接的省略号结尾。在同一元素上，行数截断优先于 `preserveWhitespace`。
- `bold`：以粗体渲染子元素。
- `italic`：以斜体渲染子元素。
- `underline`：为子元素添加下划线。
- `code`：显示命令和路径，其子元素与 `text` 相同。在 `code` 内嵌套 `bold` 可强调某个参数。code 会在子元素之间保留空格和换行，按八列制表位展开制表符，并使用终端主题的代码颜色。
- `link`：使用 `props.href` 将子元素链接到绝对 HTTP(S) URL。
- `badge`：显示简短的状态标签，例如 `{"type":"badge","props":{"color":"success"},"children":["passing"]}`。badge 接受一个字符串、一个图标，或两者各一个（顺序不限）。它会折叠标签中的空白并保持在一行内。若要在标签前显示对勾，使用 `[{"type":"icon","props":{"name":"check"}},"passing"]` 作为子元素。badge 颜色默认为 `secondary`，也可以是 `info`、`success`、`warning` 或 `danger`。
- `icon`：渲染由参考中的 `IconName` 命名的静态字形。图标可在文本中内联使用，并继承周围的样式。
- `list`：使用 `{"type":"list","children":["build","test"]}` 显示项目符号。将 `props.marker` 设置为 `"number"` 可从一开始编号，设置为 `"none"` 则条目不带标记。每个直接子元素为一个条目。换行后的行与条目文本对齐。
- `list-item`：将带样式的片段组合为单个列表条目，例如 `{"type":"list-item","children":["run ",{"type":"code","children":["tests"]}]}`。
- `string`：裸 JSON 字符串按字面文本渲染。

### 一般行为

Codex 使用 `resources/read` 请求所公布的 URI。从 `params._meta["com.openai/codex-statusline-state"]` 读取所显示线程的快照。在该 URI 处返回恰好一个文本资源，其 MIME 类型为 `application/json`，内容为 JSON 编码的 UI 树。可选的账户和用量字段可能不存在。值为 `null` 的树会清空页脚。

使用具名的主题颜色或状态颜色，以跟随用户的主题。Codex 最多接受 64 KiB 的 UI 树 JSON、16 KiB 的 UTF-8 叶节点文本、256 个非 null 节点，以及 16 层深度（根为 0）。

#### 刷新时机与错误

Codex 对快照的更改进行 300 ms 的防抖处理。它还会在上一次成功读取完成一秒后刷新，即使快照保持不变或持续变化也是如此。

每次读取尝试都有 5 秒的截止时间。Codex 对超时和 app-server 错误最多重试两次，延迟依次为 1 秒和 2 秒。超时的读取必须在延迟期间返回，Codex 才能开始下一次尝试。无效响应和传输故障会立即停止读取器。发生故障后，在 `/statusline` 中重新选择该提供方即可重新启动读取器。

### 版本管理

支持的元素、属性和值因 TUI 客户端版本而异。如果响应使用了不受支持的特性，Codex 会拒绝整个响应并显示错误。Codex 提供以下特性，帮助提供方确定受支持的特性：

- `app.ui_extensions_version` 是负责渲染的 TUI 在每次读取时发送的整数协议版本。它从正式发布时的 1 开始。更早的客户端会省略该字段，因此应按 `state.app.ui_extensions_version ?? 1` 读取。
- 附带的[支持清单](references/ui-extensions-versioning.json)给出了首个支持每个标签（`elements["row"]`）、属性（`properties["row.rowGap"]`）和具名字符串值（`values["row.wrap.wrap"]`）的版本。

如果你只针对一个 TUI 版本，直接使用其 [TypeScript 参考](references/statusline.d.ts)。对于共享的提供方，附带该清单，并在每次读取时检查客户端版本。仅当某个特性的最低版本小于或等于客户端版本时，才使用该特性。否则，选择受支持的替代方案。

### 启用与验证

自定义提供方默认可用。在你选择提供方之前，Codex 使用内置页脚。如果你在预览期间保存了提供方，升级后它可能会恢复接收快照。要停止这些读取，打开 `/statusline`，选择 **Choose a status line provider**（选择状态行提供方），然后选择 **Default status line**（默认状态行）。

要禁用自定义提供方，在所连接的 app server 的配置中设置 `features.tui_extensions_statusline = false`，并重新启动 TUI。管理员可以强制实施此设置。

通过已安装的插件安装提供方，或在所连接的 app-server 宿主上注册 stdio 命令。例如，在那里运行 `codex mcp add my-statusline -- python3 -u /absolute/path/to/statusline.py`，并使用宿主可以访问的路径和解释器。如果工作区位于单独的执行器上，则将提供方文件交给用户以复制到宿主，并告知要在那里运行的命令。

使用有代表性的快照实际调用 `tools/list` 和 `resources/read`。添加服务器后，在其工作区中开始新的对话以连接到它。打开 `/statusline`，选择 **Choose a status line provider**（选择状态行提供方），然后选择该提供方。验证切换线程会改变所显示的输入。如果发现过程失败，先关闭提供方选择器，再按 F2 查看清单和服务器查找警告。如果发现过程完成但缺少该提供方，检查 `tools/list` 中的入口点元数据。编辑 Python 文件后，重新启动其 stdio 进程以加载更改。
