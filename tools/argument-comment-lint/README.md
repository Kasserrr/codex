# argument-comment-lint

独立的 [Dylint](https://github.com/trailofbits/dylint) 库，用于强制 Rust 参数注释采用精确的 `/*param*/` 形式。

尽可能优先使用自说明的 API，而不是依赖大量注释的调用点。如果某个调用点否则会写成 `foo(false)` 或 `bar(None)` 这样，请先考虑使用枚举、具名辅助函数、newtype 或其他符合 Rust 惯用法的 API 形式；只有在更小的、保持兼容性的改动更合适时，才使用参数注释。

它提供两个 lint：

- `argument_comment_mismatch`（默认为 `warn`）：验证已有的 `/*param*/` 注释是否与解析出的被调用方参数名匹配。
- `uncommented_anonymous_literal_argument`（默认为 `allow`）：标记前面没有 `/*param*/` 注释的匿名字面量类参数，例如 `None`、`true`、`false` 和数字字面量。

字符串和字符字面量不受此限制，因为它们在调用点往往已经能够自我说明。

当方法名与解析出的参数名一致时，方法中唯一的非 self 参数也不受此限制。例如，`.enabled(false)` 解析为 `fn enabled(self, enabled: bool)` 时，本身已经能够自我说明。显式的参数注释仍会接受不匹配检查。

## 行为

给定：

```rust
fn create_openai_url(base_url: Option<String>, retry_count: usize) -> String {
    let _ = (base_url, retry_count);
    String::new()
}
```

以下写法可以接受：

```rust
create_openai_url(/*base_url*/ None, /*retry_count*/ 3);
```

以下写法会触发 `argument_comment_mismatch` 警告：

```rust
create_openai_url(/*api_base*/ None, 3);
```

以下写法只有在启用 `uncommented_anonymous_literal_argument` 时才会触发警告：

```rust
create_openai_url(None, 3);
```

## 开发

所需工具只需安装一次：

```bash
rustup toolchain install nightly-2026-08-20 \
  --component llvm-tools-preview \
  --component rustc-dev \
  --component rust-src
rustup run nightly-2026-08-20 cargo install --locked \
  cargo-dylint@6.3.0 dylint-link@6.3.0
```

运行 lint crate 的测试：

```bash
cd tools/argument-comment-lint
cargo test
```

GitHub 发布还会发布一个名为 `argument-comment-lint` 的 DotSlash 文件，适用于 macOS arm64、Linux arm64、Linux x64 和 Windows x64。发布的包中包含一个小型运行器可执行文件、捆绑的 `cargo-dylint` 以及预构建的 lint 库。

该包不是完整的 Rust 工具链。运行预构建路径仍需要通过 `rustup` 安装固定版本的 nightly 工具链：

```bash
rustup toolchain install nightly-2026-08-20 \
  --component llvm-tools-preview \
  --component rustc-dev \
  --component rust-src
```

签入的 DotSlash 文件位于 `tools/argument-comment-lint/argument-comment-lint`。`run-prebuilt-linter.py` 通过 `dotslash` 解析该文件，`just argument-comment-lint -p codex-core` 等针对特定包的运行使用的就是这条路径。全仓库运行现在通过原生 Bazel aspect 进行：它调用自定义的 `rustc_driver`，并复用由 Bazel 管理的 Rust 依赖元数据，而不是为每个 crate 启动一次 `cargo dylint`。对于正在迭代 lint crate 本身的人，`run.py` 中仍提供从源码构建的路径。

Unix 归档布局为：

```text
argument-comment-lint/
  bin/
    argument-comment-lint
    cargo-dylint
  lib/
    libargument_comment_lint@<nightly>-<target>.dylib|so
```

在 Windows 上，相同的布局以 `.zip` 形式发布，文件名则使用 `.exe` 和 `.dll`。

DotSlash 将包入口点解析为 `argument-comment-lint/bin/argument-comment-lint`（在 Windows 上为 `.exe`）。该运行器会找到同级捆绑的 `cargo-dylint` 二进制文件和 `lib/` 下唯一打包的 Dylint 库，在需要时将库文件名规范化为不含宿主三元组的 nightly 渠道名，然后使用仓库默认的 `DYLINT_RUSTFLAGS` 和 `CARGO_INCREMENTAL=0` 设置调用 `cargo-dylint dylint --lib-path <that-library>`。

仓库的 `run-prebuilt-linter.py` 包装器会调用捆绑的 `cargo-dylint`，并自行规范化库文件名。它确保 `rustup` shim 在 `PATH` 中始终位于任何直接的工具链 `cargo` 二进制文件之前，并在环境尚未提供 `RUSTUP_HOME` 时，根据 `rustup show home` 设置它。当前的 Windows Dylint 驱动路径需要额外导出这个 `RUSTUP_HOME`。

如果你要更改 lint crate 本身，请使用从源码构建的包装器：

```bash
./tools/argument-comment-lint/run.py -p codex-core
```

从仓库根目录对 `codex-rs` 运行该 lint：

```bash
just argument-comment-lint
bazel build --config=argument-comment-lint -- \
  $(./tools/argument-comment-lint/list-bazel-targets.sh)
./tools/argument-comment-lint/run-prebuilt-linter.py -p codex-core
just argument-comment-lint -p codex-core
```

如果未提供包选择，`just argument-comment-lint` 现在默认对 `//codex-rs/...` 使用 Bazel aspect 路径。Python 包装器仍然是按包范围运行的备用途径，并且除非你显式缩小目标集合，否则底层 Cargo 调用仍默认使用 `--all-targets`，因此针对特定包的包装器运行默认会覆盖仅测试的调用点。Bazel 入口点使用 `tools/argument-comment-lint/list-bazel-targets.sh` 显式添加内部的手动 `*-unit-tests-bin` Rust 目标，这样既能覆盖内联 `#[cfg(test)]` 调用点，又不会引入无关的手动发布目标。

仓库运行默认还会将 `argument_comment_mismatch` 和 `uncommented_anonymous_literal_argument` 提升为错误：

```bash
./tools/argument-comment-lint/run-prebuilt-linter.py -p codex-core
```

包装器通过设置 `DYLINT_RUSTFLAGS` 来做到这一点，并且不会改动已有的显式设置。除非你已经设置过，否则它还会默认设置 `CARGO_INCREMENTAL=0`，因为当前的 nightly Dylint 流程在本地可能会触发 rustc 增量编译 ICE。要在临时运行中覆盖该行为：

```bash
DYLINT_RUSTFLAGS="-A argument-comment-mismatch -A uncommented-anonymous-literal-argument" \
CARGO_INCREMENTAL=1 \
  ./tools/argument-comment-lint/run.py -p codex-core
```

要覆盖显式缩小的目标选择，或在脚本中明确指定：

```bash
./tools/argument-comment-lint/run-prebuilt-linter.py -p codex-core -- --all-targets
```
