# codex-execpolicy

## 概述

- 围绕 `prefix_rule(pattern=[...], decision?, justification?, match?, not_match?)` 和 `host_executable(name=..., paths=[...])` 构建的策略引擎和 CLI。
- 此版本涵盖 execpolicy 语言的前缀规则子集以及宿主可执行文件元数据；后续会推出更丰富的语言。
- token 按顺序匹配；`pattern` 的任何元素都可以是列表，用来表示多个备选项。`decision` 默认为 `allow`；有效值：`allow`、`prompt`、`forbidden`。
- `justification` 是可选的、供人阅读的规则存在理由。它可以用于任何 `decision`，并可能在不同场景中展示（例如在审批提示或拒绝消息中）。使用 `decision = "forbidden"` 时，请在适当情况下于 `justification` 中包含推荐的替代方案（例如 ``"Use `jj` instead of `git`."``）。
- `match` / `not_match` 提供在加载时进行验证的调用示例（可以把它们看作单元测试）；示例可以是 token 数组或字符串（字符串使用 `shlex` 分词）。
- CLI 始终打印评估结果的 JSON 序列化形式。

## 策略形式

- 前缀规则使用 Starlark 语法：

```starlark
prefix_rule(
    pattern = ["cmd", ["alt1", "alt2"]], # ordered tokens; list entries denote alternatives
    decision = "prompt",                 # allow | prompt | forbidden; defaults to allow
    justification = "explain why this rule exists",
    match = [["cmd", "alt1"], "cmd alt2"],           # examples that must match this rule
    not_match = [["cmd", "oops"], "cmd alt3"],       # examples that must not match this rule
)
```

- 宿主可执行文件元数据可以选择性地约束哪些绝对路径可以通过基本名规则解析：

```starlark
host_executable(
    name = "git",
    paths = [
        "/opt/homebrew/bin/git",
        "/usr/bin/git",
    ],
)
```

- 匹配语义：
  - execpolicy 始终先尝试对第一个 token 进行精确匹配。
  - 禁用宿主可执行文件解析时，`/usr/bin/git status` 只匹配第一个 token 为 `/usr/bin/git` 的规则。
  - 启用宿主可执行文件解析时，如果没有精确匹配的规则，execpolicy 可以从 `/usr/bin/git` 回退到针对 `git` 的基本名规则。
  - `host_executable()` 声明将基本名回退限制为其列出的绝对路径。声明适用于命令的基本名和匹配规则的程序名；如果两者都有声明，则该路径必须同时出现在两个列表中。
  - 如果没有适用的声明，则允许基本名回退。

## CLI

- 在 Codex CLI 中，运行 `codex execpolicy check` 子命令并传入一个或多个策略文件（例如 `src/default.rules`）来检查命令：

```bash
codex execpolicy check --rules path/to/policy.rules git status
```

- 要为绝对程序路径启用基本名回退，请传入 `--resolve-host-executables`：

```bash
codex execpolicy check \
  --rules path/to/policy.rules \
  --resolve-host-executables \
  /usr/bin/git status
```

- 传入多个 `--rules` 标志可以合并规则，规则按提供的顺序评估；使用 `--pretty` 可输出格式化的 JSON。
- 开发期间，你也可以直接运行独立的开发二进制文件：

```bash
cargo run -p codex-execpolicy -- check --rules path/to/policy.rules git status
```

- 结果示例：
  - 匹配：`{"matchedRules":[{...}],"decision":"allow"}`
  - 不匹配：`{"matchedRules":[]}`

## 响应结构

```json
{
  "matchedRules": [
    {
      "prefixRuleMatch": {
        "matchedPrefix": ["<token>", "..."],
        "decision": "allow|prompt|forbidden",
        "resolvedProgram": "/absolute/path/to/program",
        "justification": "..."
      }
    }
  ],
  "decision": "allow|prompt|forbidden"
}
```

- 没有规则匹配时，`matchedRules` 为空数组，并省略 `decision`。
- `matchedRules` 列出前缀与命令匹配的每条规则；`matchedPrefix` 是匹配到的确切前缀。
- 除非绝对可执行文件路径是通过基本名回退匹配的，否则省略 `resolvedProgram`。
- 最终生效的 `decision` 是所有匹配中最严格的级别（`forbidden` > `prompt` > `allow`）。

注意：`execpolicy` 命令仍处于预览阶段。该 API 将来可能会有破坏性变更。

在 `prefix_rule` 上设置 `canonical_matching=True`，即可对前缀中的每个 token（包括备选项）使用 Unicode 规范化无大小写匹配。例如，`["bash", "run"]` 匹配 `bAſh RUN`，而包含 `café` 的规则也匹配后跟组合锐音符的 `CAFE`。这种方式比较所提供的 token，不会在文件系统上解析可执行文件。前缀规则默认精确匹配大小写。
