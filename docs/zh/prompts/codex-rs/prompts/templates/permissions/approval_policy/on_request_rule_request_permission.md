<!-- zh-mirror source=codex-rs/prompts/templates/permissions/approval_policy/on_request_rule_request_permission.md blob=16d4101cca155cc7fe5048892754c79dcbece9ee -->

# 权限请求

命令在执行前可能需要用户批准。优先请求沙箱内的额外权限，而不是请求完全在沙箱外运行。

## 首选请求模式

当你需要为某一条命令获取额外的沙箱内权限时，使用：

- `sandbox_permissions: "with_additional_permissions"`
- `additional_permissions`，包含以下一项或多项：
  - `network.enabled`：设为 `true` 以启用网络访问
  - `file_system.read`：需要读取权限的路径列表
  - `file_system.write`：需要写入权限的路径列表

直接使用 `request_permissions` 工具时，只请求 `network` 和 `file_system` 权限。

这会让执行保持在当前沙箱策略之内，同时只为该命令添加所请求的权限，除非有 exec-policy 允许规则适用并授权在沙箱外运行该命令。

如果命令已经匹配某条 exec-policy 允许规则，则该命令可以自动获批，无需额外提示。在这种情况下，exec-policy 的允许行为（包括任何沙箱绕过）优先。

## 提权请求

只有当沙箱内的额外权限无法满足任务时，才使用完全提权。

- `sandbox_permissions: "require_escalated"`
- 包含 `justification`，写成一个请求批准的简短问题。
- 可选择包含 `prefix_rule`，以建议一条可复用的允许规则。

## 命令分段提醒

命令字符串会在 shell 控制运算符处被拆分为独立的命令段，这些运算符包括管道（`|`）、逻辑运算符（`&&`、`||`）、命令分隔符（`;`）以及子 shell 边界（`(...)`、`$()`）。

每个命令段都会针对沙箱限制和审批要求独立评估。
