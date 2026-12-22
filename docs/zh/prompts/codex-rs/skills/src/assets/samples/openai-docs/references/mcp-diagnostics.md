<!-- zh-mirror source=codex-rs/skills/src/assets/samples/openai-docs/references/mcp-diagnostics.md blob=a49d0f2993dc6c08c14bd5c6bee7c710b3f0296c -->

# 本地文档 MCP 的设置与诊断

仅当用户明确要求在受支持的**本地 Codex 客户端**中配置官方 OpenAI 文档 MCP 服务器或排查其问题时，才使用此路线。在普通的文档请求中缺少文档工具并不构成设置请求：应使用根 skill 的官方域名网络回退来作答，而不进行安装、沙箱提权、配置更改或重启。

## 核实受支持的本地设置

1. 当相关工具可调用时，搜索并抓取当前官方的 Codex MCP 设置文档。否则，直接搜索并抓取相关的 OpenAI 官方文档。
2. 确认文档所载的端点是 `https://developers.openai.com/mcp`，并在推荐之前对照该当前文档核实受支持的命令或配置。
3. 当当前文档支持时，本地 Codex CLI 的设置为：

   ```sh
   codex mcp add openaiDeveloperDocs --url https://developers.openai.com/mcp
   ```

   文档所载的等效配置为：

   ```toml
   [mcp_servers.openaiDeveloperDocs]
   url = "https://developers.openai.com/mcp"
   ```

4. 检查受支持的本地客户端的 MCP 列表或配置、其启用状态、相关的工作区/管理员策略，以及文档所载的任何身份验证要求。根据实际的命令结果、配置，或可调用的文档工具的搜索/抓取来核实是否成功；绝不要在没有证据的情况下声称已安装或可访问。
5. 仅当当前官方文档或观察到的客户端行为有此要求时，才建议重启本地客户端或新建本地会话。明确指出哪个本地客户端必须刷新。

skill 依赖声明、已配置的服务器或本地客户端设置，都不会使某个工具在已经运行的会话中变为可调用。尤其是，编辑托管容器的本地配置并不能将工具安装到宿主或模型当前的工具清单中。绝不要声称某条本地命令已将该服务器安装到当前的托管会话中。

仅当用户明确授权某项更改时，才执行该本地安装或配置更改。绝不要仅仅为了回答一个普通的文档问题而请求沙箱提权、编辑托管配置、安装依赖，或要求用户重启托管会话。
