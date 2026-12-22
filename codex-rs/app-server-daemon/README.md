# codex-app-server-daemon

> `codex-app-server-daemon` 是实验性的；在远程管理流程仍处于开发阶段期间，其生命周期契约可能会发生变化。

`codex-app-server-daemon` 支撑着机器可读的 `codex app-server` 生命周期命令，供桌面应用和移动应用等远程客户端使用。它面向通过 SSH 启动的 Codex 实例，包括需要在启用 `remote_control` 的情况下暴露 app-server 的全新开发机器。

## 平台支持

守护进程支持 Linux、macOS 和 Windows，并使用各平台特定的进程和文件锁原语。在 Windows 上启动需要一个非提升权限的终端，且其宿主允许分离的子进程。

Windows 自动附加要求规范 socket 地址不超过 AF_UNIX 的 108 字节限制（包括终止符）。如果短的 junction 别名解析后的地址超出该限制，则会回退到内嵌服务器。请使用更短的 `CODEX_HOME` 来共享守护进程；发现机制不信任可变的别名。

共享客户端使用守护进程启动时继承的环境。打开新终端或在其中清除变量，并不会清除正在运行的守护进程的环境；不提供按客户端隔离环境的功能。设置了 `CODEX_EXEC_SERVER_URL` 的调用会跳过隐式的守护进程附加，从而保留其执行器选择。如果隐式发现的守护进程无法初始化连接，TUI 会改为启动内嵌服务器。显式的 `--remote` 端点仍具有权威性，并会报告连接失败。

## 命令

```sh
codex app-server daemon start
codex app-server daemon restart
codex app-server daemon update
codex app-server daemon enable-remote-control
codex app-server daemon disable-remote-control
codex app-server daemon stop
codex app-server daemon version
codex app-server daemon bootstrap --remote-control
```

成功时，每个命令都会向 stdout 写入恰好一个 JSON 对象。使用方应解析该 JSON，而不是依赖人类可读的文本。生命周期响应会报告解析出的后端、socket 路径、本地 CLI 版本，以及（如适用）正在运行的 app-server 版本。

默认情况下，符合条件的受管守护进程会在五分钟后检查更新，之后每小时检查一次。编辑 `CODEX_HOME/app-server-daemon/settings.json` 可更改此行为：

```json
{
  "remoteControlEnabled": false,
  "shutdownGraceSeconds": 60,
  "updater": { "autoUpdateEnabled": false, "updateIntervalMinutes": 120 }
}
```

以分钟为单位的正数间隔没有设定上限。`daemon restart` 会应用启用状态；更新器在下一次等待时会读取新的间隔。该偏好设置不影响显式的 `codex update` 命令或 `daemon update`。管理员可以通过受管的 `requirements.toml`（或本地 MDM 策略；云端下发的要求无法设置此标志）同时禁止守护进程的自动更新和显式更新：

```toml
[features]
daemon_updates = false
```

`daemon update` 会选择最新的稳定版本，即使自动更新已禁用。它还会让固定版本的或本地的受管包恢复接收生产更新的资格，同时保留自动更新偏好设置。一旦已发布的安装程序和版本支持迁移，旧版安装就会迁移到专用根目录。JSON 会报告 `updated`、`noUpdate` 或 `unsupported`，并附带已安装版本和正在运行的版本。正在运行的守护进程会重启，因此活跃的或排队中的工作可能会中断；已停止的守护进程保持停止状态。安装程序出错时返回非零值。更新器使用已保存的网络设置；CLI 的 `-c` 覆盖项不会传递给它。

对于所有受管 app-server 的关闭操作，包括显式停止和重启以及由更新器触发的重启，`shutdownGraceSeconds` 默认为 60，接受 0 到 300 的整数。设为 0 时，会在请求正常退出后立即强制关闭；五分钟的最大值限定了等待时间，即使仍有回合正在运行也是如此。

## 引导流程

对于全新的 Linux 或 macOS 机器：

```sh
curl -fsSL https://chatgpt.com/codex/install.sh | sh
$HOME/.codex/packages/standalone/current/codex app-server daemon bootstrap --remote-control
```

在 Windows 上，请使用非提升权限的 PowerShell 终端，且其宿主允许 breakaway：

```powershell
irm https://chatgpt.com/codex/install.ps1 | iex
$codexHome = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $HOME '.codex' }
& "$codexHome\packages\standalone\current\bin\codex.exe" app-server daemon bootstrap --remote-control
```

`bootstrap` 可以使用任何完整的 CLI 包。如果未安装守护进程包，它会将发起调用的包复制到 `CODEX_HOME/packages/app-server-daemon`，并打印一条安装消息，而不要求确认。现有的守护进程包会被复用，包括旧版安装；损坏的选择不会被静默替换。单独的可执行文件无法提供新的安装。

它会将守护进程设置记录在 `CODEX_HOME/app-server-daemon/` 下，并将 app-server 作为由 pidfile 支撑的分离进程启动。当自动更新已启用、安装程序选择了稳定的 `latest` 渠道，且受管二进制文件支持更新器命令时，它会启动一个分离的更新器循环。

## 安装与更新情形

新的守护进程使用 `CODEX_HOME/packages/app-server-daemon/current/bin/codex`（在 Windows 上为 `codex.exe`）。该包包含可执行文件及其辅助程序。仅针对守护进程的安装程序更新不会改动用户的 CLI 命令和 shell 设置。

先前启动的旧版守护进程会保留 `CODEX_HOME/packages/standalone/current`，包括其扁平的二进制布局（如果存在）。启动和定期更新会继续使用该位置。显式的生产更新会先准备并验证一个兼容的专用包，然后停止旧版更新器和守护进程，选择新包，并且只重启先前正在运行的守护进程。旧的 CLI 包文件和选择保持不变。

| 情形                                                                            | 启动什么                                               | 此守护进程是否会获取新的二进制文件？                     | 正在运行的 app-server 最终是否会自行切换到更新的二进制文件？                             |
| ------------------------------------------------------------------------------- | ------------------------------------------------------ | -------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| 已运行 latest 渠道的安装程序；在启用自动更新的情况下使用 `start` 或 `bootstrap` | 受管二进制文件，以及（受支持时）分离的更新器           | 受支持时，平台的安装程序会按配置的周期运行。             | 受支持时，正在运行的服务器会先使用新的二进制文件重启，然后更新器再替换自身。             |
| 安装程序选择了明确指定的版本；使用 `bootstrap`                                  | 仅受管二进制文件                                       | 否；所选版本保持固定。                                   | 否；显式重启会使用所选的二进制文件。                                                     |
| 其他工具更新了受管二进制文件                                                    | 全新启动或显式重启会使用它；正在运行的服务器会被复用。 | 是，当 latest 渠道的更新器正在运行时，按配置的周期获取。 | 在变更期间一直运行的更新器，会在下一次安装程序成功运行时比较二进制内容，并先刷新服务器。 |

### 受管包

对于专用的以及保留的旧版守护进程安装：

- 生命周期命令使用所选的守护进程包，与发起调用的 CLI 版本无关；它们不会隐式替换现有的包
- 支持 `bootstrap`
- 受管的 `start`、`restart` 和 `bootstrap` 仅在为稳定的 latest 渠道版本启用了自动更新，且其受管二进制文件支持更新器命令时，才会确保存在唯一一个由 pid 支撑的分离更新器循环
- 安装程序会将 latest 渠道的选择与 `current` 一并记录；选择明确指定的版本会清除该记录，即使该版本当前就是最新版本。更新器会在持有安装锁时再次检查该选择，因此进行中的更新无法覆盖新的固定版本
- 在安装程序开始记录渠道选择之前完成的安装，需要重新进行一次 `latest` 安装才能选择加入自动更新；在此之前，守护进程会继续提供 app-server 服务，但不更新所选版本
- 成功刷新后，如果 app-server 正在运行且受管二进制文件的内容发生了变化，更新器会先使用该二进制文件重启 app-server，之后才替换自身的进程映像
- 更新器循环不会在系统重启后持续存在；重启后的受管启动会再次启动它

### 带外更新

此守护进程不会监视任意可执行文件是否被替换。如果其他工具更新了受管二进制文件路径：

- 已在运行的更新器会在下一次成功的定期安装程序运行中注意到受管二进制文件的变化；如果 app-server 正在运行，它会先刷新 app-server，待替换进程成功启动后再刷新自身
- 如果在同版本二进制文件替换期间更新器不存在，则之后的受管启动会恢复更新器，但无法推断正在运行的服务器先前的可执行文件标识；请使用 `codex app-server daemon restart` 刷新服务器

## 生命周期语义

`start` 是幂等的，会在 app-server 准备好在 Unix 控制 socket 上响应正常的 JSON-RPC initialize 握手后返回。

`restart` 会停止所有受管守护进程，然后重新启动。

`enable-remote-control` 和 `disable-remote-control` 会持久化供后续启动使用的启动设置。如果受管 app-server 已在运行，它们会重启它，使新设置立即生效。

顶层的 `codex remote-control start` 会为受管守护进程启用并持久化远程控制，覆盖已保存的禁用值。它会根据需要启动或引导守护进程。不带参数的 `codex remote-control` 在符合条件时使用受管守护进程；`codex remote-control --no-daemon` 会运行一个单独的前台服务器。`codex remote-control stop` 会停止受管守护进程，但不清除其已保存的远程控制偏好设置。`daemon start` 和 `daemon restart` 使用该已保存的偏好设置。`daemon bootstrap` 则根据 `--remote-control` 设置它（省略时为禁用）。

`stop` 会先发送正常终止请求，如果进程在配置的宽限期过后仍然存活，则强制终止它。

所有会产生变更的生命周期命令都按 `CODEX_HOME` 串行化，因此并发的 `start`、`restart`、`enable-remote-control`、`disable-remote-control`、`stop` 或 `bootstrap` 不会与另一个进行中的生命周期操作发生竞争。

## 状态

守护进程将其本地状态存储在 `CODEX_HOME/app-server-daemon/` 下：

- `settings.json`：远程控制启动设置和更新器偏好设置
- `app-server.pid`：app-server 进程记录
- `app-server-updater.pid`：由 pid 支撑的独立更新器循环
- `daemon.lock`：守护进程范围的生命周期串行化
