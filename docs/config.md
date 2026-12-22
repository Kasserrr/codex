# 配置

基础配置说明请参阅[此文档](https://developers.openai.com/codex/config-basic)。

高级配置说明请参阅[此文档](https://developers.openai.com/codex/config-advanced)。

完整的配置参考请参阅[此文档](https://developers.openai.com/codex/config-reference)。

## 生命周期 hook

管理员可以在 `requirements.toml` 中设置顶层的 `allow_managed_hooks_only = true`，以忽略用户、项目和会话的 hook 配置，同时仍允许来自 requirements 和受管配置层的受管 hook。此设置仅在 `requirements.toml` 中受支持；将其放入 `config.toml` 不会启用仅限受管 hook 的模式。
