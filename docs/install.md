## 安装与构建

### 系统要求

| 要求              | 详情                                                                |
| ----------------- | ------------------------------------------------------------------- |
| 操作系统          | macOS 12+、Ubuntu 20.04+/Debian 10+，或 Windows 11（**通过 WSL2**） |
| Git（可选，推荐） | 2.23+，用于内置的 PR 辅助功能                                       |
| RAM               | 最低 4 GB（推荐 8 GB）                                              |

### DotSlash

GitHub Release 中还包含一个用于 Codex CLI 的 [DotSlash](https://dotslash-cli.com/) 文件，名为 `codex`。借助 DotSlash 文件，只需向源代码管理提交一个轻量级 commit，就能确保所有贡献者使用同一版本的可执行文件，无论他们在哪个平台上开发。

### 从源码构建

```bash
# Clone the repository and navigate to the root of the Cargo workspace.
git clone https://github.com/openai/codex.git
cd codex/codex-rs

# Install the Rust toolchain, if necessary.
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup component add rustfmt
rustup component add clippy
# Install helper tools used by the workspace justfile:
cargo install --locked just
# DotSlash fetches pinned development tools such as buildifier on first use.
cargo install --locked dotslash
# Install nextest for the `just test` helper.
cargo install --locked cargo-nextest

# Build Codex.
cargo build

# Launch the TUI with a sample prompt.
cargo run --bin codex -- "explain this codebase to me"

# After making changes, use the root justfile helpers (they default to codex-rs):
just fmt
just fix -p <crate-you-touched>

# Run the relevant tests (project-specific is fastest), for example:
just test -p codex-tui
# `just test` runs the test suite via nextest:
just test
# Avoid `--all-features` for routine local runs because it increases build
# time and `target/` disk usage by compiling additional feature combinations.
```

## 跟踪 / 详细日志

Codex 使用 Rust 编写，因此支持通过 `RUST_LOG` 环境变量配置其日志行为。

默认情况下，每次启动 TUI 都会在 `$CODEX_HOME/log/tui/` 下写入各自的明文诊断信息。每次运行保留最近的两个文件，每个最大 1 MiB。TUI 启动时会移除已有 72 小时不活跃的运行所留下的文件。这些文件不包含内嵌 app-server 的事件和 span，并使用固定的过滤器，因此 `RUST_LOG=off` 不会禁用它们。

设置 `log_dir` 会将这些文件移至 `<log_dir>/tui/`，并额外启用一个遵循 `RUST_LOG` 的 `codex-tui.log`。

```bash
codex -c log_dir=./.codex-log
tail -F ./.codex-log/codex-tui.log
```

非交互模式（`codex exec`）默认使用 `RUST_LOG=error`，但消息会直接内联打印，因此无需监视单独的文件。

有关配置选项的更多信息，请参阅 Rust 文档中关于 [`RUST_LOG`](https://docs.rs/env_logger/latest/env_logger/#enabling-logging) 的说明。
