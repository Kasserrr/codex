# ThreadManager 示例

一个小型的一次性二进制程序：使用 `codex-core-api` 中的 `ThreadManager` 启动一个 Codex 线程，提交单个用户回合，并打印最终的助手消息。

身份验证使用 `CODEX_HOME` 下已配置的凭据存储，包括 `cli_auth_credentials_store`、`mcp_oauth_credentials_store` 和 `features.secret_auth_storage`。本地受管的身份验证要求和身份验证路由设置会得到遵循。这同样适用于 `cargo run` 构建。其他执行设置仍采用该示例的内置配置。

```sh
cargo run -p codex-thread-manager-sample -- "Say hello"
```

使用 `--model` 覆盖已配置的默认模型：

```sh
cargo run -p codex-thread-manager-sample -- --model gpt-5.2 "Say hello"
```

也可以通过 stdin 管道传入提示词：

```sh
printf 'Say hello\n' | cargo run -p codex-thread-manager-sample
```
