# 工作流策略

本目录中的工作流做了拆分：拉取请求可以快速获得便于评审的信号，而 `main` 仍会执行完整的跨平台验证。

## 拉取请求

- 必需检查针对 GitHub 的合成合并提交运行，而不是仅针对拉取请求的头部提交。这样会包含 `main` 上已有的改动，并在冲突进入该分支之前将其发现。
- `bazel.yml` 是 Rust 代码合并前的主要验证路径。它在受支持的 Bazel 目标上运行 Bazel `test` 和 Bazel `clippy`，其中包括对内联 `#[cfg(test)]` 代码做 lint 所需的、生成的 Rust 测试二进制文件。
- `rust-ci.yml` 有意让 Cargo 原生的 PR 检查保持精简：
  - `cargo fmt --check`
  - `cargo shear`
  - 在 Linux、macOS 和 Windows 上运行 `argument-comment-lint`
  - 当该 lint 或其工作流接线发生变化时，运行 `tools/argument-comment-lint` 包测试

## 合并到 `main` 之后

- `bazel.yml` 也会在推送到 `main` 时运行。这会重新验证合并后的 Bazel 路径，并填充公开的 GCS 缓存。
- `rust-ci-full.yml` 是完整的 Cargo 原生验证工作流。它把较重的检查移出 PR 路径，但仍在合并后对其进行验证：
  - 完整的 Cargo `clippy` 矩阵
  - 完整的 Cargo `nextest` 矩阵，通过各平台基于归档的分片运行
  - 在 Windows x64 上交叉编译的 Windows ARM64 nextest 归档，随后在原生 Windows ARM64 分片上重放
  - release 配置的 Cargo 构建
  - 跨平台的 `argument-comment-lint`
  - Linux 远程环境测试

## 经验法则

- 如果某项构建/测试/clippy 检查可以用 Bazel 表达，优先把 PR 阶段的版本放在 `bazel.yml` 中。
- 让 `rust-ci.yml` 保持足够快，使其通常不会成为 PR 延迟的主要来源。
- `rust-ci-full.yml` 只用于 Bazel 尚未取代的重量级 Cargo 原生覆盖。

### 公开的 Bazel 操作缓存

在 `openai/codex` 中将 `CODEX_BAZEL_GCS_BUCKET` 和 `CODEX_BAZEL_GCS_WORKLOAD_IDENTITY_PROVIDER` 设置为 GitHub Actions secret。它们标识存储桶及其 GitHub OIDC 提供方。作业用自己的身份换取临时的 Google 凭据。对受保护的 main 的推送会填充缓存。受保护的 main 上的手动触发和 Rust 发布标签可以读取缓存。拉取请求在没有 GCS 凭据的情况下构建。

在一次 main 推送填充了缓存，并且另一个独立的运行器报告远程缓存命中之后，将仓库变量 `CODEX_BAZEL_RELEASES` 设置为 `true`，即可在 Rust 发布标签上构建额外的 Bazel 产物。发布工作流会为构建、签名和打包作业选择同一个构建系统矩阵。Cargo 产物仍是默认选项。

公开的 Bazel CI 通过后，在 main 分支规则集中将 `Bazel result` 检查设为必需。它报告完整 Bazel 工作流的结果。
