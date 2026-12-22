# codex-utils-pty

用于在 PTY（伪终端）或普通管道下启动交互式进程的轻量级辅助工具。公共 API 十分精简，且两种后端保持一致，调用方可以根据需要切换（例如启用或禁用 TTY）。

## API 概览

- `spawn_pty_process(program, args, cwd, env, arg0, size)` → `SpawnedProcess`
- `spawn_pipe_process(program, args, cwd, env, arg0)` → `SpawnedProcess`
- `spawn_pipe_process_no_stdin(program, args, cwd, env, arg0)` → `SpawnedProcess`
- `combine_output_receivers(stdout_rx, stderr_rx)` → `broadcast::Receiver<Vec<u8>>`
- `conpty_supported()` → `bool`（仅对 Windows 有意义；在其他平台始终为 true）
- `TerminalSize { rows, cols }` 以字符单元格为单位指定 PTY 尺寸。
- `ProcessHandle` 提供：
  - `writer_sender()` → `mpsc::Sender<Vec<u8>>`（stdin）
  - `resize(TerminalSize)`
  - `close_stdin()`
  - `has_exited()`、`exit_code()`、`terminate()`
- `SpawnedProcess` 汇集了 `session`、`stdout_rx`、`stderr_rx` 和 `exit_rx`（oneshot 退出码）。

## 使用示例

```rust
use std::collections::HashMap;
use std::path::Path;
use codex_utils_pty::combine_output_receivers;
use codex_utils_pty::spawn_pty_process;
use codex_utils_pty::TerminalSize;

# tokio_test::block_on(async {
let env_map: HashMap<String, String> = std::env::vars().collect();
let spawned = spawn_pty_process(
    "bash",
    &["-lc".into(), "echo hello".into()],
    Path::new("."),
    &env_map,
    &None,
    TerminalSize::default(),
).await?;

let writer = spawned.session.writer_sender();
writer.send(b"exit\n".to_vec()).await?;

// Collect output until the process exits.
let mut output_rx = combine_output_receivers(spawned.stdout_rx, spawned.stderr_rx);
let mut collected = Vec::new();
while let Ok(chunk) = output_rx.try_recv() {
    collected.extend_from_slice(&chunk);
}
let exit_code = spawned.exit_rx.await.unwrap_or(-1);
# let _ = (collected, exit_code);
# anyhow::Ok(())
# });
```

对于非 TTY 子进程，换用 `spawn_pipe_process` 即可；API 的其余部分保持不变。
使用 `spawn_pipe_process_no_stdin` 可强制关闭 stdin（读取 stdin 的命令会立即遇到 EOF）。

## 测试

单元测试位于 `src/lib.rs`，覆盖两种后端（PTY 下的 Python REPL 和基于管道的 stdin 往返）。运行方式：

```
just test -p codex-utils-pty --no-capture
```
