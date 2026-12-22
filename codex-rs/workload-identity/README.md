# 工作负载身份断言

该 crate 用断言换取短期有效的 OpenAI 访问令牌。交换逻辑会将访问令牌缓存在内存中，并在需要刷新时重新获取断言。login crate 根据进程环境选择并固定断言来源。

从文件获取仍是默认方式：设置 `OPENAI_FEDERATION_RULE_ID` 和一个绝对路径的 `OPENAI_IDENTITY_TOKEN_FILE`。每次交换都会重新打开该文件。

若要在 Unix 上通过 SPIFFE Workload API 获取，请为持有凭据的 Codex 进程配置：

```sh
export OPENAI_FEDERATION_RULE_ID="<federation-rule-id>"
export OPENAI_IDENTITY_TOKEN_SOURCE="spiffe"
export SPIFFE_ENDPOINT_SOCKET="unix:///run/spire/agent.sock"
export OPENAI_SPIFFE_AUDIENCE="<audience-accepted-by-the-federation-rule>"
export OPENAI_SPIFFE_ID="spiffe://example.org/workload"
```

如果 agent 恰好返回一个 JWT-SVID，则 `OPENAI_SPIFFE_ID` 是可选的。在 SPIFFE 模式下，必须取消设置 `OPENAI_IDENTITY_TOKEN_FILE`。仅凭环境中已有的 `SPIFFE_ENDPOINT_SOCKET` 不会选用工作负载身份验证。不支持 TCP 端点。远程 app-server 部署需要该 socket 位于负责身份验证的宿主上。

Codex 携带 SPIFFE 安全元数据调用标准的 `FetchJWTSVID` RPC。它会在交换期间将 JWT-SVID 保存在内存中，并在后续获取时重新连接。连接和请求的总时间上限为十秒。签名和有效期验证仍由令牌端点负责。agent 可能会复用 JWT-SVID；启用断言重放保护的部署必须相应地配置其签发方。

agent 的工作负载证明策略控制哪些进程可以获取该身份。此功能不会为沙箱中的工具增加 socket 权限，也不会使 bearer 令牌与宿主绑定。OpenAI 专用的 WIF 设置会从模型启动的环境中移除；标准的 SPIFFE 端点变量对其他工作负载保持现有行为。
