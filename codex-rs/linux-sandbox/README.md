# codex-linux-sandbox

本 crate 负责产出：

- 一个用于 Linux 的 `codex-linux-sandbox` 独立可执行文件，与 Node.js 版 Codex CLI 捆绑发布
- 一个 lib crate，以 `run_main()` 的形式公开该可执行文件的业务逻辑，以便
  - `codex-exec` CLI 可以检查其 arg0 是否为 `codex-linux-sandbox`，如果是，则以 `codex-linux-sandbox` 的方式执行
  - `codex` 多功能工具 CLI 也应如此

该辅助程序使用 bubblewrap 进行文件系统和命名空间隔离，使用 seccomp 进行系统调用过滤。`src/seccomp.rs` 设置 `PR_SET_NO_NEW_PRIVS` 并安装 seccomp 过滤器。`src/linux_run_main.rs` 通过 `LinuxSandboxCommand` 协调这些阶段。端到端测试覆盖位于 `tests/suite/sandbox.rs` 和其他套件模块中。

<a id="transparent-tcp"></a>

### 透明 TCP

```sh
codex sandbox --transparent-tcp --permission-profile db -- psql -h pg.example
```

Rust 沙箱辅助程序包含 TCP 栈。Codex 会自动启动它。Linux 宿主需要在 `PATH` 中提供发行版的 `bwrap`，并具备用户和网络命名空间、IPv6，以及对 `/dev/net/tun` 的读写权限。对于原生数据库端口，请使用完整的托管 SOCKS5 模式。透明 TCP 默认使用 PID 隔离，在专用环境中也支持 exec-server 的 `--linux-sandbox-pid-namespace=inherit`。有关代理配置、执行器范围的捕获以及 HTTP CONNECT 路由，请参阅 [exec-server 设置](../exec-server/README.md#transparent-tcp)。

私有 DNS stub 最多可将 8,192 个名称映射到 `198.18.0.0/15` 和 `fdc0:de00::/96` 中的稳定地址。中继将原始名称和端口发送给带归属信息的代理；字面地址（包括来自 hosts 文件的条目）按 IP 检查。未知的合成地址会被拒绝。环回流量保留在本地。每个桥接允许 128 个并发连接。TCP 栈已满时，客户端会重试其初始 SYN。中继通过两端端点以及套接字在私有命名空间 TCP 表中的 inode 来识别每个原生套接字。关闭该套接字会取消其待处理的审批连接，即使其他客户端正在使用同一目标也是如此。仅关闭写入端的客户端仍可接收回复。通用 UDP、QUIC、ICMP、旧版 Landlock 和 procfs 回退不在此模式的范围内。

使用 PID 隔离时，中继在该命名空间的 PID 1 进程中运行。它退出时，内核会终止该 PID 命名空间中的其余进程。使用 PID 继承时，监督进程将中继和命令作为独立的子进程运行。清理方式取决于哪个进程先退出。

- 如果中继先终止，监督进程会向命令的进程组以及命令本身发送 `SIGKILL`。已离开该组的后代进程可能继续存活。
- 如果监督进程先终止，中继和命令会收到父进程死亡触发的 `SIGKILL`。后台后代进程即使仍在命令的进程组中，也可能继续存活。这是继承 PID 模式在启动器终止时的一项既有限制。

关闭透明 TCP 时，只要当前工作目录之外的 `PATH` 中有可用的 `bwrap`，Codex 就优先使用找到的第一个。如果 `bwrap` 存在但版本过旧、不支持 `--argv0`，辅助程序会继续使用系统 bubblewrap，并在内层重新执行时切换到不使用 `--argv0` 的兼容路径。如果缺少 `bwrap`，辅助程序会回退到随 Codex 一起发布的内置 `codex-resources/bwrap` 二进制文件。缺少 `bwrap` 时，Codex 还会显示启动警告，让用户知道它正在回退到内置辅助程序。当 bubblewrap 无法创建用户命名空间时，Codex 会通过同一启动警告路径发出提示。WSL2 遵循正常的 Linux bubblewrap 路径。WSL1 不支持 bubblewrap 沙箱，因为它无法创建所需的用户命名空间，所以 Codex 会拒绝将进入 bubblewrap 路径的沙箱化 shell 命令。

**当前行为**

- 旧版 `sandbox_mode` 配置仍受支持，并会在沙箱执行前转换为 `PermissionProfile`。
- Bubblewrap 是默认的文件系统沙箱。
- 如果当前工作目录之外的 `PATH` 中存在 `bwrap`，辅助程序会使用它。
- 如果 `bwrap` 存在但版本过旧、不支持 `--argv0`，辅助程序会在内层重新执行时使用不带 `--argv0` 的兼容路径。
- 如果缺少 `bwrap`，辅助程序会回退到内置的 `codex-resources/bwrap` 路径。
- 如果缺少 `bwrap`，Codex 还会显示启动警告，而不是由沙箱辅助程序直接打印。
- 如果 bubblewrap 无法创建用户命名空间，Codex 会显示启动警告，而不是等到运行时出现沙箱失败。
- WSL2 使用正常的 Linux bubblewrap 路径。
- WSL1 不支持 bubblewrap 沙箱；对于需要 bubblewrap 路径的沙箱化 shell 命令，Codex 会在调用 `bwrap` 之前予以拒绝。
- 受文件系统限制的执行需要 bubblewrap。对于这些策略，旧版 Landlock 选项会被拒绝，因为它无法隔离 app-server 的 Unix 套接字。升级时请禁用 `features.use_legacy_landlock`。
- Bubblewrap 会保留 `PermissionProfile` 中嵌套的只读和拒绝文件系统规则。
- 托管代理路由需要 bubblewrap 的网络命名空间，即使设置了 `features.use_legacy_landlock` 也是如此。
- bubblewrap 处于活动状态时，辅助程序会在建立文件系统视图后，在进程内应用 `PR_SET_NO_NEW_PRIVS` 和 seccomp 过滤器。受限网络策略会阻止网络系统调用；受文件系统限制但网络在其他方面不受限的策略仍会阻止 `AF_VSOCK` 套接字。所有过滤模式都会阻止 `io_uring`，以防绕过套接字族限制。
- bubblewrap 处于活动状态时，文件系统默认通过 `--ro-bind / /` 设为只读。
- bubblewrap 处于活动状态时，可写根目录通过 `--bind <root> <root>` 叠加。
- bubblewrap 处于活动状态时，可写根目录下受保护的子路径（例如 `.git`、解析后的 `gitdir:` 和 `.codex`）会通过 `--ro-bind` 重新设为只读。
- bubblewrap 处于活动状态时，重叠的拆分策略条目按路径具体程度的顺序应用，因此范围更窄的可写子路径可以重新开放范围更宽的只读或拒绝父路径，而范围更窄的拒绝子路径仍然优先。例如，`/repo = write`、`/repo/a = none`、`/repo/a/b = write` 会保持 `/repo` 可写、拒绝 `/repo/a`，并将 `/repo/a/b` 重新开放为可写。
- bubblewrap 处于活动状态时，不可读的 glob 条目会在启动沙箱前展开，匹配的文件会在 bubblewrap 中被遮蔽：

  ```text
  Prefer:   rg --files --hidden --no-ignore --glob <pattern> -- <search-root>
  Fallback: internal globset walker when rg is not installed
  Failure:  any other rg failure aborts sandbox construction
  ```

  用户可以按权限配置限制扫描深度：

  ```toml
  [permissions.workspace.filesystem]
  glob_scan_max_depth = 2

  [permissions.workspace.filesystem.":workspace_roots"]
  "**/*.env" = "none"
  ```

- bubblewrap 处于活动状态时，对于可写根目录内路径中含符号链接的受保护路径以及不存在的受保护路径，会通过在该符号链接或第一个缺失的路径组成部分上挂载 `/dev/null` 来阻止访问。
- bubblewrap 处于活动状态时，辅助程序通过 `--unshare-user` 显式隔离用户命名空间。默认情况下，它还会通过 `--unshare-pid` 创建 PID 命名空间。
- bubblewrap 处于活动状态且网络受限、没有代理路由时，辅助程序还会通过 `--unshare-net` 隔离网络命名空间。
- 在托管代理模式下，辅助程序使用 `--unshare-net` 以及内部的 TCP->UDS->TCP 路由桥接，使工具流量只能到达已配置的代理端点。
- 在托管代理模式下，桥接就绪后，seccomp 允许在隔离的网络命名空间内使用 IP 套接字，并阻止新建独立的 `AF_UNIX` 套接字，除非授予了 `dangerously_allow_all_unix_sockets`。相关进程之间的通信仍允许使用 Unix 套接字对。
- bubblewrap 处于活动状态时，默认通过 `--proc /proc` 挂载全新的 `/proc`。使用 PID 隔离的透明 TCP 需要此挂载，挂载失败时会中止启动。使用 PID 继承时，它使用现有的 `/proc` 视图，并在启动命令前检查中继能否看到套接字身份。在其他模式下，如果该挂载被拒绝，则保留继承的 `/proc`，但仍创建 PID 命名空间，从而保留现有的回退行为。`--no-proc` 同样保留继承的 `/proc`，且不会禁用 PID 隔离。在这些情况下，沙箱内的进程 ID 可能与 `/proc` 所显示的不同。默认调用不会发送新的辅助程序标志，因此仍与较旧的辅助程序兼容。
- 专用环境的可信预配流程可以启动 `codex exec-server --linux-sandbox-pid-namespace=inherit`。这项仅限启动时的设置同时适用于进程辅助程序和文件系统辅助程序；仓库配置和命令环境变量无法启用它。辅助程序会收到新的 `--inherit-pid-namespace` 选项，这需要更新后的辅助程序；请将辅助程序和启动标志一起部署。继承会同时复用调用方的 PID 命名空间和 `/proc`，并省略 `--unshare-pid` 和 `--as-pid-1`。这会保留进程查找能力，但允许沙箱化命令向其他相同 UID 的进程（包括执行器）发送信号。使用 `:minimal` 时，现有的 `/proc` 以只读方式绑定，保留其容器遮蔽；显式的文件系统拒绝规则随后应用。文件系统、用户、IPC、网络、seccomp 以及现有的容器 `/proc` 遮蔽仍然有效。默认的 `isolate` 模式保留 PID 隔离。

**说明**

- CLI 入口是 `codex sandbox`；由宿主操作系统选择沙箱后端。
