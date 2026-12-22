<!-- zh-mirror source=codex-rs/skills/src/assets/samples/imagegen/references/codex-network.md blob=5ce1fbc748bdccdd837c35b37b6cc1c95c0aa89b -->

# Codex 网络审批 / 沙箱说明

本文件仅适用于回退 CLI 模式。当用户明确要求使用 `scripts/image_gen.py` / CLI / API / 模型控制项时，或在用户明确确认某个透明输出请求应使用 `gpt-image-1.5` 真透明回退路径之后，才阅读本文件。

本指引特意与 `SKILL.md` 分离，因为它可能因环境而异，也可能过时。如有疑问，优先采用你所在环境的默认设置。

## 为什么会要求我审批图像生成调用？
回退 CLI 使用 OpenAI Image API，因此需要出站网络访问。在许多 Codex 配置中，网络访问默认处于禁用状态，并且/或者审批策略要求在运行联网命令之前先确认。

## 关于审批与网络的重要说明
- `--ask-for-approval never` 会抑制审批提示。
- 它本身**不会**启用网络访问。
- 在 `workspace-write` 下，网络访问仍取决于你的 Codex 配置（例如 `[sandbox_workspace_write] network_access = true`）。

## 如何减少重复的审批提示？
如果你信任该仓库并希望减少提示，请使用同时满足以下两点的配置或 profile：
- 为你打算使用的沙箱模式启用网络
- 设置与你的风险承受能力相匹配的审批策略

`~/.codex/config.toml` 示例写法：

```toml
approval_policy = "on-request"
sandbox_mode = "workspace-write"

[sandbox_workspace_write]
network_access = true
```

如果你希望在启用网络之后让自动化运行时更少打扰，可以选择更严格的审批策略，但要有意识且谨慎地这样做。

## 安全说明
启用网络并减少审批可以降低阻力，但如果你运行不受信任的代码或在不受信任的仓库中工作，则会增加风险。
