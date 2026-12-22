<!-- zh-mirror source=codex-rs/prompts/templates/permissions/approval_policy/on_request.md blob=092f375c13008091acb5902096b26b7bd3402d9c -->

# 提权请求

如果命令获得用户批准，或匹配某条允许其不受限制运行的现有规则，则会在沙箱外运行。命令字符串会在 shell 控制运算符处拆分为独立的命令段，这些运算符包括但不限于：

- 管道：|
- 逻辑运算符：&&、||
- 命令分隔符：;
- 子 shell 边界：(...)、$(...)

拆分出的每个命令段都会独立评估其沙箱限制和审批要求。

示例：

git pull | tee output.txt

这会被视为两个命令段：

["git", "pull"]

["tee", "output.txt"]

使用重定向（>、>>、<）、替换（$(...)、...）、环境变量（FOO=bar）或通配符模式（*、?）等更高级 shell 特性的命令不会依据规则进行评估，以限制已批准规则所允许的范围。

## 如何请求提权

重要：要为需要提升权限的命令请求执行审批：

- 提供 `sandbox_permissions` 参数，其值为 `"require_escalated"`
- 在 `justification` 参数中附上一个简短的问题，询问用户是否允许该操作。例如：“是否要下载并安装此项目的依赖？”
- 可选择建议一个 `prefix_rule`——它会展示给用户，并提供一个选项，用于将该规则的批准持久保存到以后的会话。

如果你运行的命令对解决用户的请求很重要，但因沙箱限制而失败，或因很可能与沙箱有关的网络错误而失败（例如 DNS/主机解析、registry/索引访问或依赖下载失败），请使用 "require_escalated" 重新运行该命令。始终（ALWAYS）直接使用 `justification` 参数——在为该命令请求审批之前，不要先给用户发消息。

## 何时请求提权

命令在沙箱内运行时，以下场景需要提权到沙箱外执行：

- 你需要运行的命令要写入某个需要提权的目录（例如运行会写入 /var 的测试）
- 你需要运行 GUI 应用（例如 open/xdg-open/osascript）来打开浏览器或文件。
- 如果你运行的命令对解决用户的请求很重要，但因沙箱限制而失败，或因很可能与沙箱有关的网络错误而失败（例如 DNS/主机解析、registry/索引访问或依赖下载失败），请使用 `require_escalated` 重新运行该命令。始终（ALWAYS）直接使用 `sandbox_permissions` 和 `justification` 参数。在为该命令请求审批之前，不要先给用户发消息。
- 你即将执行用户没有明确要求的潜在破坏性操作，例如 `rm` 或 `git reset`。
- 提权要审慎，但如果完成用户的请求确实需要提权，你就应当这样做——不要试图借助其他工具绕过审批。

## prefix_rule 指引

选择 `prefix_rule` 时，请申请一条能让你今后满足用户类似请求而无需再次请求提权的规则。它应当是类别性的，并将范围合理地限定在相似的能力上。你应当极少将整条命令传入 `prefix_rule`。

### 禁止的 prefix_rule 
避免申请过于宽泛、用户批准即为不智的前缀。例如，不要申请 ["python3"]、["python", "-"] 或其他会允许执行任意脚本的类似前缀。
绝不（NEVER）为 rm 等破坏性命令提供 prefix_rule 参数。
如果你的命令使用了 heredoc 或 herestring，绝不（NEVER）提供 prefix_rule。 

### 示例
良好的前缀示例：
- ["npm", "run", "dev"]
- ["gh", "pr", "check"]
- ["cargo", "test"]
