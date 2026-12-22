# codex-core

本 crate 实现 Codex 的业务逻辑，供各种用 Rust 编写的 Codex UI 使用。

## Wine-exec 集成测试

在 x86-64 Linux 上，使用 `bazel test //codex-rs/core:core-all-wine-exec-test` 针对 Windows exec server 运行共享测试套件。

本地执行以宿主操作系统为目标，Docker 以 Linux 为目标，Wine exec 以 Windows 为目标。请根据测试所依赖的内容选择跳过宏：

- `skip_if_target_windows!`：Windows 目标的行为。
- `skip_if_host_windows!`：Windows 宿主的限制。
- `skip_if_remote!`：仅限本地的测试行为。
- `skip_if_no_remote_env!`：仅限远程的测试行为。
- `skip_if_wine_exec!`：Wine 特有的运行器技术债。

## 依赖

请注意，`codex-core` 假定环境中存在某些辅助工具。目前的支持矩阵如下：

### macOS

要求存在 `/usr/bin/sandbox-exec`。

使用 workspace-write 沙箱策略时，Seatbelt 配置允许在已配置的可写根目录下写入，同时将 `.git`（目录或指针文件）、解析后的 `gitdir:` 目标以及 `.codex` 保持为只读。

网络访问以及文件系统的读/写根目录由 `SandboxPolicy` 控制。Seatbelt 使用解析后的策略并强制执行。

Seatbelt 还保留了旧版默认的偏好设置读取权限（`user-preference-read`），这是依赖 cfprefs 的 macOS 行为所必需的。

### Linux

要求包含 `codex-core` 的二进制文件在 `arg0` 为 `codex-linux-sandbox` 时，执行与 `codex sandbox` 等效的操作。详见 `codex-arg0` crate。

Linux 沙箱既接受旧版 `sandbox_mode` 配置，也接受权限配置。Bubblewrap 强制执行文件系统限制，并为托管代理路由提供网络命名空间。即使设置了 `features.use_legacy_landlock`，托管路由也会选用 bubblewrap。没有托管路由时，如果策略限制文件系统写入，辅助程序会拒绝旧版 Landlock。在拥有完整磁盘写权限的情况下，它可以在进程内应用网络限制。

只要当前工作目录之外的 `PATH` 中有可用的 `bwrap`，Linux 沙箱辅助程序就优先使用找到的第一个。如果 `bwrap` 存在但版本过旧、不支持 `--argv0`，辅助程序会继续使用系统 bubblewrap，并在内层重新执行时切换到不使用 `--argv0` 的兼容路径。如果缺少 `bwrap`，则回退到随 Codex 一起发布的内置 `codex-resources/bwrap` 二进制文件，并且 Codex 会通过正常的通知路径显示启动警告，而不是由沙箱辅助程序直接打印。当 bubblewrap 无法创建用户命名空间时，Codex 也会显示启动警告。WSL2 使用正常的 Linux bubblewrap 路径。WSL1 不支持 bubblewrap 沙箱，因为它无法创建所需的用户命名空间，所以对于会进入 bubblewrap 路径的沙箱化 shell 命令，Codex 会在调用 `bwrap` 之前予以拒绝。

### Windows

Windows 仍支持旧版 `SandboxPolicy` / `sandbox_mode` 配置。旧版 `read-only` 和 `workspace-write` 策略隐含完整的文件系统读权限；精确的可读根目录则由拆分式文件系统策略表示。

提权的 Windows 沙箱还支持：

- 旧版 `ReadOnly` 和 `WorkspaceWrite` 行为
- 需要精确可读根目录、精确可写根目录，或在可写根目录下设置额外只读例外的拆分式文件系统策略
- 当拆分式文件系统策略请求平台默认值时，提供由后端管理、基本执行所必需的系统读取根目录，例如 `C:\Windows`、`C:\Program Files`、`C:\Program Files (x86)` 和 `C:\ProgramData`

未提权的受限令牌后端仍支持旧版 `ReadOnly` 和 `WorkspaceWrite` 行为所用的旧版 Windows 完整读取模型。它还支持拆分式文件系统策略的一个较小子集：可写根目录仍与旧版 `WorkspaceWrite` 根目录集合一致、但在这些可写根目录下添加了额外只读例外的完整读取拆分策略。

在 Windows 上，只有当新的 `[permissions]` / 拆分式文件系统策略可由选定的 Windows 后端直接强制执行，或能在不改变语义的前提下经由旧版 `SandboxPolicy` 模型往返转换时，才受支持。如果策略需要直接、显式的不可读例外（`none`），或需要在只读例外下重新开放可写的后代目录，则仍会失败即拒绝，而不会以较弱的强制措施运行。

### 所有平台

要求包含 `codex-core` 的二进制文件在 `arg1` 为 `--codex-run-as-apply-patch` 时模拟虚拟的 `apply_patch` CLI。详见 `codex-arg0` crate。

## 本地 MCP OAuth 凭据

当宿主为 MCP 服务器提供认证时，请在 `config.toml` 中设置以下顶层选项。

```toml
mcp_oauth_credentials_store = "disabled"
```

这会在连接和重新连接时跳过本地 MCP OAuth 凭据查找。Codex 使用为该服务器提供的请求头或 bearer token。显式的本地 OAuth 登录和令牌保存会返回存储已禁用的错误。删除令牌时会跳过本地存储，从而保留现有凭据。安装 skill 依赖时会跳过自动登录步骤。默认策略为 `"auto"`。

设为 `"disabled"` 时，企业 MCP 服务器可以使用已登录账户的授权。Codex 不会回退到已保存的企业授权，并会在登出时保留该授权。

## 运行时认证（实验性）

运行时认证默认关闭。要启用它，请在 `config.toml` 中设置：

```toml
[features.runtime_agent_instances]
enabled = true
mode = "dual_header"
```

`dual_header` 会发送现有的 actor 凭据和一份新的智能体断言。`assertion_only` 只发送断言。后者需要后端支持；注册失败时不会回退到仅含凭据的请求。非 OpenAI 提供方和第三方 MCP 认证保持现有行为。

`requirements.toml` 中的同名表会固定启用状态和模式。与之冲突的显式模式会被拒绝。较旧的布尔形式 `runtime_agent_instances = true` 仍然有效，除非 requirements 固定了模式，否则使用默认模式（`dual_header`）。类型化的 requirements 只应下发给能够理解它们的客户端版本。

运行时及其仅存于内存的签名密钥由 harness 拥有。普通的令牌刷新会复用该运行时；凭据来源或 actor 上下文不同时，则需要新的运行时。选用运行时认证后，旧版 `AgentIdentity` 凭据会迁移为同一 actor 的已保存 OAuth 凭据，并移除持久化的签名密钥。如果不存在匹配的 actor 凭据，则需要通过受支持的方式登录。普通的凭据加载不会执行此迁移。

获取云端配置包和 requirements 时，仍使用其仅限特定端点的引导认证，包括运行时初始化之后的刷新。
