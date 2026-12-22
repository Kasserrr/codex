# Rollout 追踪

只有写入诊断追踪 bundle 的那个 Codex 二进制文件本身，才会运行其 reducer。不存在跨二进制文件的重放兼容性，即使是版本号相同的不同构建之间也没有。

- 更改原始事件或载荷时，请一并更新其 writer、reducer 和受影响的 fixture。不要为其他二进制文件的追踪添加迁移、旧版解析器或测试。回退逻辑必须对应当前 writer 可能产生的情形，例如在两个事件之间中断的录制。
- 将 `state.json` 视为面向消费者的 API，将 `manifest.json` 的身份元数据视为 bundle 发现 API。每次更改 `state.json` 的 schema，包括更改同时在原始事件和 reduced state 中序列化的类型时，都要递增 `REDUCED_TRACE_SCHEMA_VERSION`，并考虑对消费者的向后兼容性。允许破坏性变更。仅涉及原始数据的更改不需要递增 reduced state 版本。
