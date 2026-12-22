# `rusty_v8` 使用方产物

本目录将 `v8` crate 接入版本精确的 Bazel 输入。在 Darwin、GNU/musl Linux 和 Windows MSVC/GNU 上，Bazel 使用方会从源码构建 V8 归档，并生成匹配的 Rust 绑定。`MODULE.bazel` 将 `RUSTY_V8_ARCHIVE` 和 `RUSTY_V8_SRC_BINDING_PATH` 接到以下面向使用方的选择器在 `@v8_targets` 中的副本：

- `//third_party/v8:rusty_v8_archive_for_target`
- `//third_party/v8:rusty_v8_binding_for_target`

Bazel 的 `v8` crate 及其原生源码目标启用了 V8 的进程内沙箱和指针压缩。

本地 Cargo 构建默认仍使用上游预构建的 `rusty_v8` 归档。部分选定的 Cargo CI、发布和打包构建会用 Codex 发布资源覆盖 `RUSTY_V8_ARCHIVE`/`RUSTY_V8_SRC_BINDING_PATH`。

源码目标强制使用工作区运行时以及沙箱/指针压缩 ABI。发布配对目标强制使用旧版 ABI 或沙箱 ABI，外加 Chromium 的固定版本运行时。目标 CPU 由具名产物决定。这些 V8 设置是内部设置；调用方不需要另外传入 V8 特性或 libc++ 标志。

当前固定的版本：

- Rust crate：`v8 = =152.2.0`
- 用于 Bazel 构建的内嵌上游 V8 源码：`15.2.124.1`

## 更新到新的 `v8` 版本

维护者提升版本时请遵循以下流程：

1. 提升 `v8` crate 版本并刷新 `codex-rs/Cargo.lock`。
2. 按照[源码依赖更新流程](#updating-source-dependencies)，更新 `MODULE.bazel` 中带版本的 Bazel 输入，以及 `third_party/v8/dependencies.bzl` 和 `abseil_repository.bzl` 中的源码固定版本。通过查询源码归档，并为每个受支持的平台生成 Torque 和快照，来验证导入的源码组。如果 V8 更改了其 BUILD 分节布局，导入器会失败，而不是静默使用旧清单；请更新该边界，并评审其固定的特性和 CPU 选择。然后刷新下文所述的匹配校验和清单以及生成的校验和。
3. 发布候选版本 PR，并确认 `v8-canary` 通过。
4. 如果 canary 为绿色，则发布 release 标签和 release 构建。
5. 独立验证已发布的、由 Codex 构建的校验和清单，并将其 SHA-256 摘要记录到 `third_party/v8/rusty_v8_<version>_release_manifests.sha256`。
6. release 构建完成后，在候选分支上重新运行构建，并确认最终产物的构建和测试均通过。

更改预构建 `rusty_v8` 的 `http_file` 输入时，请保持已签入的校验和清单与 `MODULE.bazel` 同步：

```bash
python3 .github/scripts/rusty_v8_bazel.py update-module-bazel
python3 .github/scripts/rusty_v8_bazel.py check-module-bazel
```

对于全部八个已发布的配对，请先对照已提交的 `rusty_v8_<version>_release_manifests.sha256`，验证每个已发布的 `rusty_v8_ptrcomp_sandbox_release_<target>.sha256`。将验证过的归档和绑定校验和复制到 `rusty_v8_<version>.sha256`，然后运行这些命令。它们会验证每个匹配的 `http_file` 条目，并且 CI 会阻止校验和漂移。

已发布的 release 资源应位于以下标签：

- `rusty-v8-v<crate_version>`

并使用以下原始资源名称：

- `librusty_v8_release_<target>.a.gz`
- `src_binding_release_<target>.rs`

在沙箱逐步推出期间，启用沙箱的资源会与上述现有资源一起发布在同一标签下，其原始名称中带有该 Rust crate 的沙箱特性后缀：

- `librusty_v8_ptrcomp_sandbox_release_<target>.a.gz`
- Windows MSVC 上为 `rusty_v8_ptrcomp_sandbox_release_<target>.lib.gz`
- `src_binding_ptrcomp_sandbox_release_<target>.rs`

专用的发布工作流是 `.github/workflows/rusty-v8-release.yml`。带标签的运行会从 Bazel 图本身构建发布产物：

- `//third_party/v8:rusty_v8_release_pair_x86_64_apple_darwin`
- `//third_party/v8:rusty_v8_release_pair_aarch64_apple_darwin`
- `//third_party/v8:rusty_v8_release_pair_x86_64_unknown_linux_gnu`
- `//third_party/v8:rusty_v8_release_pair_aarch64_unknown_linux_gnu`
- `//third_party/v8:rusty_v8_release_pair_x86_64_unknown_linux_musl`
- `//third_party/v8:rusty_v8_release_pair_aarch64_unknown_linux_musl`

同一次运行还会构建匹配的沙箱配对目标：

- `//third_party/v8:rusty_v8_sandbox_release_pair_x86_64_apple_darwin`
- `//third_party/v8:rusty_v8_sandbox_release_pair_aarch64_apple_darwin`
- `//third_party/v8:rusty_v8_sandbox_release_pair_x86_64_unknown_linux_gnu`
- `//third_party/v8:rusty_v8_sandbox_release_pair_aarch64_unknown_linux_gnu`
- `//third_party/v8:rusty_v8_sandbox_release_pair_x86_64_unknown_linux_musl`
- `//third_party/v8:rusty_v8_sandbox_release_pair_aarch64_unknown_linux_musl`

该工作流还会从上游 `rusty_v8` 源码构建启用沙箱的 `x86_64-pc-windows-msvc` 和 `aarch64-pc-windows-msvc` 归档/绑定配对。这些特定于 ABI 的输出无法由 Codex 的 Bazel Windows GNU 工具链产生。

Bazel 图固定了与 `rusty_v8 v152.2.0` 所用相同的 libc++、libc++abi 和 llvm-libc 源码修订版本。具名的 release 和 sandbox-release 配对目标会选用这些头文件，并将匹配的运行时对象并入最终的静态归档，使使用方可以在启用 `v8` crate 默认的 `use_custom_libcxx` 特性时链接它。该配置档让目标文件和捆绑的运行时都保持在 Chromium 的 `std::__Cr` ABI 命名空间中，而不会将这些对象与工具链 libc++ 的默认命名空间混用。部分选定的 Cargo 发布和打包构建使用这些已发布的归档。显式的 Bazel 预构建归档目标仍然可用；在 Linux 上，它们会解压到私有输出，并将 `gnu_libcxx_shared_exception_symbols.txt` 中列出的十个共享的 `std::logic_error` 和 `std::runtime_error` 构造函数及赋值入口点弱化。libc++ 将这些异常函数保留在跨内联 ABI 命名空间的 `std::` 中；因此，如果两个运行时都被链接，工具链的定义会优先。接受 Chromium 的 `std::__Cr::string` 的构造函数在 V8 归档中仍为强符号。经过验证的输入和生产方的归档绝不会被修改。这依赖于 libc++ 共享的异常对象 ABI；更新任一 libc++ 修订版本时，都必须保证原生 GNU 链接/运行时检查持续通过。上述 Bazel 配对目标直接指向源码目标，因此新的 release 或 canary 绝不会依赖较旧的已发布副本。

Windows x64 和 ARM64 的沙箱归档及匹配的 Rust 绑定使用选定的封闭式（hermetic）`@llvm` clang-cl 工具链及其声明的 Microsoft SDK：`//third_party/v8:v8_152_2_0_x86_64_pc_windows_msvc_bazel` 和 `//third_party/v8:v8_152_2_0_aarch64_pc_windows_msvc_bazel`。生产方选择器 `//third_party/v8:rusty_v8_native_windows_archive_for_target` 和 `//third_party/v8:rusty_v8_native_windows_binding_for_target` 直接选择源码输出。两者使用相同的沙箱、指针压缩、目标 CPU 和 Chromium libc++ 配置档。绑定使用 V8 编译时的头文件和宏定义，因此其大小与归档一致，包括 CppGC 成员。

Windows 分发归档对 V8、Chromium libc++ 及其原生依赖使用已发布的 MSVC 宽字符 stdio 模式（`_CRT_STDIO_ISO_WIDE_SPECIFIERS=0`）。原生 Windows CI 会检查 COFF 指令，并在 x64 和 ARM64 上链接并运行一个标准 MSVC C++ 使用方程序，该程序包含 `<cstdio>` 并调用 `v8__V8__IsSandboxEnabled()`。Cargo 会针对该暂存归档及其生成的绑定运行 V8 运行时测试。

仓库内的 Bazel 使用方链接另一份从源码构建的归档，它采用封闭式工具链的 ISO stdio 模式（`1`），并配有匹配的绑定。两个配对使用相同的 V8 源码、沙箱配置和固定版本的 Chromium libc++。

绑定生成通过标准 rules_rs 工具链使用已发布的 hermeticbuild bindgen v0.0.4 可执行文件。它们内嵌的 LLVM 23.1.2 libclang 与选定的 LLVM 资源头文件匹配；Codex 不会从源码构建 bindgen 或 libclang。

绑定生成复用 `V8_COPTS`，包括 MSVC 上原生的 `/std:c++20`。clang-cl bindgen 动作以 CL 驱动模式直接传递工具链参数和调用方参数，而不会转换它们的头文件搜索或警告语义。

由 Codex 维护的引擎策略在以下方面保留 GN 的 MSVC 默认值：由 GC 管理的微任务队列、随机 Wasm 模块生成、禁用即将弃用警告，以及外部 TypedArray 后备存储。其他源码目标保留已发布的 Unix 策略，包括 64 字节的内联 TypedArray 阈值。生成的 Rust 绑定使用同一阈值；绝不要将原生的 64 字节阈值与 GN 的零大小绑定常量配对使用。这些是固定的平台选择，而不是额外的开发者构建开关。

私有 libc++ 配置档会设置 `@llvm//config:nostdincxx`，并显式提供 Chromium 固定版本的 libc++ 头文件和归档。Windows MSVC 配置档还会设置 `@llvm//config:nostdlibxx`。这些设置的作用域限于目标：不相关的执行工具保留其默认的 C++ 运行时。V8 自身的生成器二进制文件会在执行转换（execution transition）之后显式重新应用私有运行时策略。这两个标志都不会屏蔽 C 头文件、SDK、CRT、compiler-rt 或独立的 unwinder。

原生 Windows V8 工作流负责为这些交叉构建目标提供经批准的 Linux 执行环境，并使用静态 CRT 构建它们。

Torque 和其他普通生成器在 Linux 上执行。MSVC 快照生成器是使用同一 `@llvm` 工具链编译的 Windows 载荷。`rules_wine` 会选择在 Windows 上直接执行，或在 Linux 上使用其固定版本的 Wine 运行时。Linux ARM64 worker 使用该运行时捆绑的 FEX 来运行 x64 生成器；x64 和 ARM64 目标均使用现有的 `//:rbe` 平台。这使 V8 的 Windows 宿主 unwind 写入器保持启用，包括生成的 `.pdata`/`.xdata`。进行 ARM64 构建时，请选择 `@llvm//platforms:windows_aarch64_msvc`。

原生 Windows ARM64 使用 ARM64 生成器来生成 ARM64 快照。其他 MSVC 组合使用 x64 生成器，包括 V8 的 x64 宿主 ARM64 生成器。现有的 GNU 快照动作及其在 Windows 本地的 CI 执行保持不变。现有的 MSVC 汇编到 C++ 的转换也予以保留。

Darwin 和 Linux 的发布及 CI Cargo 构建使用 `RUSTY_V8_ARCHIVE` 加上下载的 `RUSTY_V8_SRC_BINDING_PATH`，直接指向这些 `openai/codex` 发布资源。我们不使用 `RUSTY_V8_MIRROR`，因为上游 `v8` crate 硬编码了 `v<crate_version>` 标签布局，而我们的产物发布在 `rusty-v8-v<crate_version>` 下。

不要跨 crate 版本混用产物。归档和绑定必须与 `codex-rs/Cargo.lock` 中确切解析出的 `v8` crate 版本匹配。

## 源码依赖的归属

Darwin、Linux GNU/musl 和 Windows 源码目标使用由 Codex 维护的 Abseil、Highway、simdutf、ICU、fast_float、dragonbox 和 fp16 仓库。`dependencies.bzl` 声明固定版本的导入；此处的 `*.BUILD.bazel` 覆盖层声明 V8 使用的目标。Abseil、Highway 和 simdutf 通过 `dependency_config.bzl` 应用其 C++ 运行时设置；ICU 在自己的覆盖层中定义其设置。

`engine_repository.bzl` 获取固定版本的 V8 源码，并将 Codex 的引擎 BUILD 安装到 `@v8` 中。每次获取时，都会从固定版本的上游 BUILD 中读取源码 filegroup，包括新增、移除或重新排序的组。导入器会拒绝缺失的边界、格式错误或为空的分节，以及新的编译目标。只有两个已知的 Dragonbox 和 FP16 声明会被跳过，因为依赖覆盖层已经提供了它们。`v8_binary` 是有效的 V8 语法，但升级时必须对照由 Codex 维护的引擎 BUILD 评审编译目标。上游的 `bazel/config` 平台和 CPU 包会被复用；只有 CPU 设置从 CLI 标志改为内部设置。`v8_defs.patch` 记录了该变更，以及 Codex 与上游 `bazel/defs.bzl` 的差异：内部 ABI/运行时设置及其可见性、libc++ 头文件/运行时、Windows 编译器和链接器设置，以及快照生成。所有引擎规则（包括 Torque 和 V8 的测试配置辅助代码）都从该文件加载。引擎 BUILD 负责特性策略和依赖目标。对于源码目标和发布配对目标，ABI、运行时和 CPU 设置由 `artifact_profile.bzl` 一并选定。

V8 私有的 Abseil 从固定的 20250814.1 源码构建，并将 `codex_v8_lts_20250814` 用于其受支持的内联命名空间选项。Protobuf 保留常规的共享 Abseil 模块及其 `lts_20250814` 命名空间。两者可以链接到同一个二进制文件中，而不会使为不同 C++ 运行时构建的函数相互介入（interpose）。没有任何 V8 依赖需要在共享的 `rules_cc` 库中加入 hook。

<a id="updating-source-dependencies"></a>

### 更新源码依赖

这些依赖会随每次 V8 源码升级一并评审。源码固定版本没有自动更新器：上文的预构建校验和命令及其 CI 检查验证的是已发布的归档/绑定配对，而不是这些源码修订版本。Bazel 会验证声明的下载哈希和 Git 修订版本；它不会替我们选择它们。

以根 `MODULE.bazel` 中 `engine_repository(name = "v8")` 的 V8 标签（当前为 `15.2.124.1`）作为输入。读取该标签**未打补丁的** `DEPS` 和 `MODULE.bazel`；`@v8` 有意不包含上游的 MODULE。升级时，还要对照新的 `bazel/defs.bzl` 评审 `v8_defs.patch`，并运行 V8 源码 canary。补丁能够干净地应用，本身并不能验证新的上游默认值或代码生成行为。

```bash
v8_tag=15.2.124.1 # Replace with the V8 source tag selected for this upgrade.
gh api "repos/v8/v8/contents/DEPS?ref=$v8_tag" \
  -H 'Accept: application/vnd.github.raw+json' |
  rg -n -A 2 "'third_party/(highway/src|icu|dragonbox/src|fp16/src|fast_float/src|simdutf)'"
gh api "repos/v8/v8/contents/MODULE.bazel?ref=$v8_tag" \
  -H 'Accept: application/vnd.github.raw+json' | rg 'bazel_dep\(name = "abseil-cpp"'
```

- `v8_highway`、`v8_icu`、`v8_dragonbox`、`v8_fp16`：复制各自的 DEPS 提交。对于 Highway，请在归档 URL 和 strip prefix 中使用该提交。
- `v8_fast_float`：使用 DEPS 提交。如果选择 release 标签归档，请验证该标签解析到该提交，例如 `gh api repos/fastfloat/fast_float/git/ref/tags/v8.2.10 --jq '.object'`（附注标签需解引用）。当前的 v8.2.10 等于 DEPS 提交 `34164f5`。
- `v8_simdutf`：DEPS 指向的是 Chromium 的 vendoring 仓库，而不是 simdutf 源码仓库。请读取该 DEPS 提交处的元数据：

  ```bash
  simdutf_chromium=f7356eed293f8208c40b3c1b344a50bd70971983 # from new DEPS
  curl -fsSL "https://chromium.googlesource.com/chromium/src/third_party/simdutf/+/$simdutf_chromium/README.chromium?format=TEXT" |
    base64 -d
  ```

  将其 `Version:` 与上游 release 标签匹配，并在接受该源码形式之前检查 Chromium 的本地改动。Chromium 引入的是合并（amalgamated）后的文件；我们构建的是上游的 `src/simdutf.cpp`。在当前固定版本处，它报告的版本为 7.7.0，但其 `Revision: da645ece` 早于 v7.7.0 标签。这只是版本匹配，并不断言两个仓库的提交或字节一致。
- `v8_abseil`：遵循 V8 未打补丁的 MODULE 中的 `abseil-cpp`，而不是其 Chromium DEPS 的 vendor 修订版本。请同时刷新 `abseil_repository.bzl` 的 release 归档及其受保护的内联命名空间；V8 命名空间必须保持私有。

对于每个 `http_archive`/`download_and_extract` 源，请对确切的新 URL 计算哈希，而不是对同一提交的另一份归档计算：

```bash
source_url='https://github.com/google/highway/archive/2607d3b5b0113992fe84d3848859eae13b3b52c1.tar.gz'
curl -fsSL "$source_url" | shasum -a 256
# For an integrity= field (Abseil) instead:
curl -fsSL "$source_url" | openssl dgst -sha256 -binary | openssl base64 -A
```

将十六进制摘要记录到 `sha256` 中，或者为 base64 摘要加上 `sha256-` 前缀后用于 `integrity`。对照其声明的源码评审每个匹配的 BUILD 覆盖层，然后在受支持的平台上构建 V8 生成器以及源码/归档目标。常规的 V8 canary/release 检查验证的是最终得到的引擎；它们不能证明被替换的源码与上游版本等价。
