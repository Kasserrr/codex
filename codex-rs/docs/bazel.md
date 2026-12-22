# codex-rs 中的 Bazel

本仓库使用 Bazel 构建 `codex-rs` 下的 Rust 工作区。Cargo 仍是 crate 和特性（feature）的唯一事实来源，而 Bazel 提供封闭式（hermetic）构建、工具链和跨平台产物。

截至 2026 年 6 月 1 日，这套配置仍是实验性的，我们正在使其趋于稳定。

## 总体布局

- `../MODULE.bazel` 定义 Bazel 依赖和 Rust 工具链。
- `rules_rs` 通过 `crate.from_cargo(...)` 从 `codex-rs/Cargo.toml` 和 `codex-rs/Cargo.lock` 导入第三方 crate，并在 `@crates` 下公开它们。
- `../defs.bzl` 提供 `codex_rust_crate`，它封装了 `rust_library`、`rust_binary` 和 `rust_test`，使 Bazel 目标与 Cargo 约定保持一致。它提供了一组合理的默认值，适用于大多数第一方 crate，但某些情况下可能需要调整。
- `codex-rs/*/BUILD.bazel` 中的每个 crate 通常都使用 `codex_rust_crate`，如果该 crate 需要额外的编译期或运行时数据或其他定制，则会做一些调整。

## 在本地运行 Bazel

仓库根目录的 `justfile` 提供了常用的 Bazel 入口：

```bash
just bazel-test
just bazel-clippy
```

普通的本地 `bazel` 和 `just` 调用都在本地运行。签入仓库的 Bazel 配置没有定义第三方远程缓存或远程执行端点。

## 演进这套配置

添加或更改 Rust 依赖时，照常更新 Cargo.toml/Cargo.lock。然后在仓库根目录刷新 Bzlmod 锁文件：

```bash
just bazel-lock-update
```

这会运行 `bazel mod deps --lockfile_mode=update`，并在需要时更新 `MODULE.bazel.lock`。请将锁文件的更改与 Cargo 锁文件的更新一并提交。

要在本地验证锁文件是否一致（与 CI 运行的检查相同），请使用：

```bash
just bazel-lock-check
```

在某些情况下，上游 crate 可能需要补丁，或需要在 `../MODULE.bzl` 中添加 `crate.annotation`，才能在 Bazel 的沙箱中构建或便于交叉编译。如果遇到问题，欢迎联系 zbarsky 或 mbolin。

添加新的 crate 或二进制文件时：

1. 照常将其添加到 Cargo 工作区。
2. 创建一个调用 `codex_rust_crate` 的 `BUILD.bazel`（示例可参考附近的 crate）。
3. 如果某个依赖需要特殊处理（编译期/运行时数据、集成测试所需的额外二进制文件、环境变量等），你可能需要调整 `codex_rust_crate` 的参数来进行配置。一种常见的定制是设置 `test_tags = ["no-sandbox]`，让测试在沙箱外运行。应尽量避免这样做，但在某些情况下是必要的，例如测试本身使用了 Seatbelt（沙箱同样使用它，而它不能嵌套）。为限制影响范围，可以考虑将此类测试隔离到单独的 crate 中。

如果遇到构建问题且不确定如何进行合适的定制，欢迎联系 zbarsky 或 mbolin。

## 参考资料

- Bazel 概览：https://bazel.build/
- Bzlmod（模块系统）：https://bazel.build/external/overview
- rules_rust：https://github.com/bazelbuild/rules_rust
- rules_rs：https://github.com/bazelbuild/rules_rs
