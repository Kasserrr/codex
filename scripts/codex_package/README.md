# Codex 软件包构建器

本 Python 包包含 `scripts/build_codex_package.py` 背后的实现。顶层脚本是稳定的可执行入口点；这些模块则按职责拆分软件包构建逻辑。

通过 `just` 运行构建器：

```bash
just assemble-codex-package --help
just assemble-codex-package --variant codex-app-server
just assemble-codex-package --target x86_64-unknown-linux-gnu
```

构建器会创建一个规范的 Codex 软件包目录：

```text
.
├── codex-package.json
├── bin
│   ├── <entrypoint>[.exe]
│   ├── codex-code-mode-host[.exe]
│   └── codex-exec-server[.exe]
├── codex-resources
│   ├── bwrap                             # Linux only
│   ├── codex-command-runner.exe          # Windows only
│   └── codex-windows-sandbox-setup.exe   # Windows only
└── codex-path
    └── rg[.exe]
```

软件包目录是主要产物。`.tar.gz`、`.tar.zst` 和 `.zip` 等归档格式是该目录的序列化形式。`codex-package.json` 中的 `execServer` 字段声明所打包的执行器。安装程序根据该字段是否存在来修复缺失的执行器，同时接受早于独立二进制文件出现的旧版软件包。

如果省略 `--target`，构建器会使用当前宿主平台的发布目标。在 Linux 上，默认为 musl 目标，以便与 Codex 发布产物一致；如需进行原生 glibc 本地构建，请显式传入 GNU Linux 目标。如果省略 `--package-dir`，构建器会创建一个新的临时目录，并在软件包构建完成后打印其路径。

`--variant` 参数选择软件包入口点。支持的变体为 `codex` 和 `codex-app-server`。`--package-version` 参数设置 `codex-package.json` 中的版本；默认为 `codex-rs/Cargo.toml` 中的 `[workspace.package].version`。

## 从源码构建的产物

对于从本仓库构建的产物，如果需要且未提供预构建覆盖项，软件包构建器会在每个软件包中用一条合并的 `cargo build` 命令进行构建：

- 所有目标：选定的入口点，除非提供了 `--entrypoint-bin`
- 所有目标：`codex-code-mode-host`，除非提供了 `--code-mode-host-bin`
- 所有目标：`codex-exec-server`，除非提供了 `--exec-server-bin`
- Linux 目标：`bwrap`，除非提供了 `--bwrap-bin`
- Windows 目标：`codex-command-runner` 和 `codex-windows-sandbox-setup`，除非提供了相应的预构建辅助程序参数

默认的 cargo profile 是 `dev-small`，因为本地迭代应优先考虑快速、小体积的构建。发布作业应传入 `--cargo-profile release` 和显式目标。已经构建并签名/公证入口点的发布作业应传入 `--entrypoint-bin`，使软件包包含该二进制文件本身，而不是重新构建。

发布作业同样应传入 `--code-mode-host-bin` 和 `--exec-server-bin`，使软件包在入口点旁保留已签名的 host 和执行器。

在 Linux 和 macOS 上，对于从源码以 release profile 构建的入口点、code-mode host 和执行器二进制文件，构建器会从其**软件包副本**中剥离符号。Cargo 输出会保留符号以供调试。默认的 `--strip auto` 还会逐字节保留开发/性能分析构建和预构建输入，包括签名。使用 `--strip all` 可同时剥离预构建的第一方可执行文件副本，使用 `--strip none` 可在每个软件包副本中保留符号。请在生产签名之前进行剥离；`--strip all` 不适用于必须保留发布签名的输入。Windows MSVC 符号是独立的 PDB 文件，不包含在软件包中。

macOS 使用 `xcrun strip -S -x`，与发布流水线一致，并保留可执行文件的 ad-hoc 签名。Linux 使用 `llvm-strip`、带目标前缀的 GNU strip，或在宿主架构匹配时使用原生 GNU strip。对于交叉构建，请安装 `llvm-strip` 或传入 `--strip-tool /path/to/target-strip`。工具缺失或剥离失败会导致构建失败；如需主动选择不剥离，请使用 `--strip none`。第三方资源按原样复制。特别要注意，在 `bwrap` 的完整性摘要嵌入 Codex 之后，绝不要再对其进行剥离。

已经构建软件包资源二进制文件的发布作业还应传入相应的资源参数：Linux 软件包使用 `--bwrap-bin`，Windows 软件包使用 `--codex-command-runner-bin` 和 `--codex-windows-sandbox-setup-bin`。这样，软件包归档的创建就只是签名之后的纯暂存步骤，而不会重新构建资源。

当构建器编译 `codex-code-mode-host` 时，会使用 Bazel 构建该目标的沙箱化 V8 归档和生成的 Rust 绑定，然后将二者传给 Cargo。提供 `--code-mode-host-bin` 会跳过此步骤，即使 Cargo 需要构建其他二进制文件也是如此。如需在不使用 Bazel 的情况下构建，请设置 `V8_FROM_SOURCE=1`，或同时提供 `RUSTY_V8_ARCHIVE` 和 `RUSTY_V8_SRC_BINDING_PATH`。

`rg` 不是从本仓库构建的，因此构建器会根据 `scripts/codex_package/rg` 处的 DotSlash 清单获取它。下载的归档缓存在 `$TMPDIR/codex-package/<target>-rg` 下，只有在验证记录的大小和 SHA-256 摘要后才会重用。传入 `--rg-bin` 可改用本地 ripgrep 可执行文件。
