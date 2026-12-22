# 预配的 CLI 签名身份

预配的 CLI 有两个刻意分开的标识符：

| 用途                         | 标识符                          |
| ---------------------------- | ------------------------------- |
| 代码签名标识符               | `codex`                         |
| Bundle 标识符                | `com.openai.codex.cli`          |
| 预配的 App ID 与 keychain 组 | `<TeamID>.com.openai.codex.cli` |

代码签名标识符用于保留对现有 login keychain 条目的访问，这些条目的访问规则要求使用原始 CLI 身份。为 CLI 加上 app bundle 时，不得改变该标识符。Bundle 标识符、App ID、entitlements、profile 和获批证书仍各自独立校验。原生验证密钥使用预配的 keychain 组；它们不会取代现有 login keychain 的凭据访问规则。

即使修改新二进制文件的 designated requirement，让它同时接受两个标识符，也无法使其满足现有条目对 `codex` 的要求。由签名为 `com.openai.codex.cli` 的二进制文件创建的条目属于另一种兼容性情形：恢复 `codex` 并不会静默授权访问这些条目。

为 app bundle 签名时，签名后端必须遵从显式指定的 `--binary-identifier`。包装脚本只对 bundle 签名一次；rcodesign 会封存其元数据和资源，同时保留 `codex` 作为主可执行文件的身份。发布工具的制品 URI 和 SHA-256 摘要固定在签名环境配置中。

## 发布验证

启用 `CODEX_PROVISIONED_MACOS_CANDIDATE` 后，在两种架构的软件包都通过现有的签名、entitlement、profile、架构、stapling、Gatekeeper 和软件包冒烟检查之后，标签发布会自动发布预配归档和带版本的 `codex-provisioned` 清单。启用的预配构建若未通过验证，会阻止发布。

签名驱动的测试使用生成的凭据和打桩的原生工具，覆盖签名命令契约和失败处理。实际的 keychain 访问以及身份变更后的凭据恢复需要运行时测试；这些单元测试不能证明相关行为。
