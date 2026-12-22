# 配置 JSON Schema

我们根据 `ConfigToml` 类型为 `~/.codex/config.toml` 生成 JSON Schema，并将其提交到 `codex-rs/core/config.schema.json`，供编辑器集成使用。

当你更改 `ConfigToml`（或嵌套配置类型）中包含的任何字段时，请重新生成该 schema：

```
just write-config-schema
```
