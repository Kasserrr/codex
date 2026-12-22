# codex-process-hardening

此 crate 提供 `pre_main_hardening()`，设计为在 `main()` 之前调用（使用 `#[ctor::ctor]`），用于执行各种进程加固步骤，例如：

- 禁用核心转储
- 在 Linux 和 macOS 上禁用 ptrace 附加
- 移除危险的环境变量，例如 `LD_PRELOAD` 和 `DYLD_*`
