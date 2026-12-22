# codex-utils-cargo-bin 的 runfiles 策略

我们在所有平台上都禁用基于目录的 runfiles 策略，转而依赖清单（manifest）策略。这样可以避免 Windows 路径长度问题，并使所有平台上的本地构建与远程构建行为保持一致。Bazel 会设置 `RUNFILES_MANIFEST_FILE`，`codex-utils-cargo-bin` 的辅助函数则使用 `runfiles` crate 通过该清单解析 runfiles。

函数行为：

- `cargo_bin`：读取 `CARGO_BIN_EXE_*` 环境变量（由 Cargo 或 Bazel 设置），并在存在 `RUNFILES_MANIFEST_FILE` 时通过 runfiles 清单解析它们。不在 runfiles 环境下时，它只接受来自 `CARGO_BIN_EXE_*` 的绝对路径，否则返回错误。
- `find_resource!`：供测试用来定位相对于调用方 package 的 fixture。Bazel 使用 `codex_bazel` 编译此辅助宏，从而选择 runfiles 查找方式，而不会嵌入构建 worker 的 Cargo 源码目录。缺少 runfiles 会产生错误。当 runfiles 不可用时，Cargo 构建保留相对于 `CARGO_MANIFEST_DIR` 的回退方式。
- `resolve_cargo_runfile`：为 Cargo 构建保留源码目录查找；Bazel 构建则返回“不支持的操作”错误。这也能防止 `repo_root` 回退到构建 worker 的源码目录。

背景资料：

- https://bazel.build/docs/runfiles
- https://bazel.build/docs/runfiles#runfiles-manifest
