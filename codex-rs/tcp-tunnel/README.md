# SSH 门户传输

将 `codex tcp-tunnel --environment-id ENV` 用作 OpenSSH 的 `ProxyCommand`。该辅助程序优先使用 QUIC/HTTP/3，250 ms 后启动 TLS/HTTP/2，并选用已验证网关最先接受的、经过身份验证的 CONNECT。传输建立、凭据获取和准入共用一个十秒的建立截止时间。SSH 字节绝不会跨传输重放。

当标准 HTTPS 代理设置选中某个代理时，辅助程序会使用该路由，不再尝试直连 QUIC。它遵循 `HTTPS_PROXY`、`ALL_PROXY`、`NO_PROXY` 以及受支持的操作系统代理配置，通过隧道连接到网关，并在发送准入凭据之前验证网关的 TLS 证书。直连 TCP 时，会让解析出的各个地址相互竞速，直至 TLS 和 HTTP/2 就绪。

原生 OAuth 会自动回退。请不要设置 `--transport`（默认值为 `auto`）。如果 HTTP/3 CONNECT 被阻断，TCP 尝试仍可能成功。如果 HTTP/2 CONNECT 也被阻断，辅助程序会通过 WebSocket 重试一次。阻断是指返回 405、501，或带有 `Server: Zscaler/...` 的 403。普通的 401 或 403 会终止建立过程。如果 TLS 选定了 HTTP/1.1，辅助程序会直接使用 WebSocket。所有尝试共用同一网关、代理、TLS 信任、凭据和十秒截止时间。显式配置的 HTTP 代理仍必须允许建立通往网关的外层隧道。

用于诊断时，`--transport websocket` 会强制使用升级方式，`--transport connect` 则将辅助程序限制为只使用 H3/H2。

升级请求是对 `/v1/tcp-tunnel` 的 GET，携带原生 OAuth 请求头和 `portals-tcp-v1` 子协议。每条二进制消息最多承载 64 KiB。空的二进制消息表示该方向的 EOF。任何一侧都可以先结束写入。远端 EOF 会关闭通往 SSH 的管道，而剩余的上传会继续进行。两个方向都结束后，网关会关闭 WebSocket。

桌面端使用相同的 stdio 路径，并配合私有目录中的一次性 `--token-file`。OAuth 使用环境 ID 和已发布的端口。旧版 JWT 准入使用 `--target IP:PORT`，并始终使用 CONNECT。辅助程序只有在验证网关之后才会读取并删除令牌文件。每个辅助进程都由 SSH 拥有。多路复用由 OpenSSH ControlMaster 负责。

在 Linux 上，运行 `codex-rs/tcp-tunnel/tests/real-ssh.sh`，可通过真实的 OpenSSH 服务器和 HTTP/3 隧道，验证完整上传以及本地 stdin 仍打开时的远端退出。它需要 OpenSSH、Python、`timeout` 以及常规的 Rust 测试工具。
