# 原生语音源码输入

此阶段为私有捆绑的、基于 GStreamer 的音频运行时固定并准备源码，包括其原生依赖和构建工具。它不会编译原生库、将其链接到 Codex 中，也不会启用语音。

`sources.json` 记录了 11 个归档的版本、URL 和 SHA-256 摘要：

| 用途 | 源码 |
| --- | --- |
| GStreamer 框架和插件源码 | `gstreamer`、`gst-plugins-base`、`gst-plugins-good` |
| 支持性原生库 | `glib`、`libffi`、`pcre2`、`zlib`、`proxy-libintl` |
| 音频编解码器 | `opus` |
| 构建工具，而非运行时库 | `meson`、`ninja` |

GLib 的归档中还包含 `gvdb`；它会被记录，但不会单独获取。这些输入不包括原生构建所需的完整平台工具链。

Bazel 使用标准的 `http_archive` 规则，根据该清单获取、验证、解包并缓存归档。请从仓库根目录运行：

```sh
bazel build //third_party/voice:sources
```

如果要在没有 Bazel 的情况下离线准备，请使用 Python 3.12 或更高版本，以及一个文件名与清单匹配的现有归档目录：

```sh
python3 third_party/voice/prepare_sources.py --archives /path/to/archives --output /path/to/new-sources
python3 -m unittest discover -s third_party/voice -p 'test_*.py'
```

适配器会验证归档的摘要和边界，然后使用 Python 的 `tarfile` 数据过滤器解压。在支持链接的情况下，它会保留链接；在无法创建链接时（包括在 Windows 上），则复制链接在归档中的目标。它拒绝使用已存在的输出目录，并会清理不完整的输出。`prepared.json` 记录的是准备成功，而不是解压后的目录树在后续编辑后的完整性。

普通 CLI 构建不会运行这两条路径。Bazel 的 `:sources` 目标为 `manual`，因此通配符构建不会获取这些归档。`:source_inputs` 为独立使用者导出清单和适配器；`:sources` 公开带有 Bazel 构建元数据的已解压归档。这两个目标都不会编译库。

校验和确立的是输入的身份，而不是安全性或许可证批准。原生编译、最终的 Cargo/Bazel 链接、已安装的包、最低操作系统支持以及双工音频验证仍是独立的阶段。这些输入并不意味着已与 Rust 使用者共享 Opus 构建，也不意味着依赖数量已减少。

Rust `opus` 0.4.0 可通过 Socket 获取。添加 Rust 传输依赖以及建立共享的 Opus 构建，仍是单独的集成工作。

## 原生开发输入

私有原生 CI 作业还会从同一个经过检查的 prefix 产出 `sdk.tar.gz`。它包含头文件（包括目标的 GLib 配置）、开发库名称、导入库/静态库以及 pkg-config 元数据。`sdk.json` 记录目标、源码提交、固定的清单以及每个导出文件的哈希。共享库的字节必须与原生检查回执一致；其他开发文件在导出时计算哈希。这是来源证明，而不是真实性检查。

Meson 使用其标准选项生成可重定位的 pkg-config 元数据。使用者必须将 `PKG_CONFIG_LIBDIR` 限制为该 SDK，清除 `PKG_CONFIG_PATH`，并且对 libffi/PCRE2/zlib 的元数据也使用 `pkg-config --define-prefix`。只导出所需的原生元数据；采集端的 Opus 使用 `opusic-sys`。SDK 导出不会更改原生库的加载器路径。这些构建输入不能取代单独的运行时投影，也绝不会被复制到用户的 Codex 包中。最终的辅助程序链接以及移动后包的执行仍是单独的集成工作；导出 SDK 并不会启用语音。

Rust GStreamer 绑定还会链接 GLib 的 GIO 库。其 pkg-config 元数据包含在 SDK 中，运行时准备过程会将其加载器标识与七个插件一并视为显式的依赖根。GIO 来自同一个固定的 GLib 构建；它不是另一个源码包，也不是 GStreamer 插件。它的传递导入必须通过相同的私有库和系统导入检查。

## 原生构建配方

`bazel build //third_party/voice:native_prefix` 使用 Bazel 声明的源码归档、C/C++ 编译器和 SDK 标志、LLVM ranlib、CMake、Make、pkg-config 和 Python 运行同一个配方。它支持 x64/ARM64 上相匹配的原生 macOS 和 Linux GNU 2.28 工具链目标；Windows 继续使用下文的独立配方。macOS 最低版本来自所选的 CcToolchain。这个手动目标不属于普通的通配符 CLI 构建。Mac 上的 libffi 部分链接需要来自 Command Line Tools 的 Apple `/usr/bin/ld`；LLVM 编译器和常规的最终链接标志仍继续使用。

根模块为所有 foreign_cc 的 Make 使用者（包括 pkg-config 的引导过程）注册了现有的固定版本 built-Make 工具链，而不是选用宿主的 Make。该配方仍需要宿主的标准 Unix 实用工具和 `/bin/bash`；它不是完全封闭（hermetic）的构建。

该目标导出原始的 `prefix.tar` 和 `built.json` 回执（即 `receipt` 输出组）。它们是构建输入，而不是可重定位的 SDK 或运行时包。该目标不提供 Rust GStreamer 构建脚本注解，也不更改辅助程序的加载器路径。上游构建失败的日志会出现在操作输出中。

`build_native.py` 使用相同的归档，在新的输出目录中运行未经修改的上游构建系统。Unix 构建接受可重复的 `--c-flag=...`、`--cxx-flag=...`、`--link-flag=...` 以及可选的 `--ar`/`--ranlib` 输入。这些覆盖项在 Windows 上会被拒绝；环境中的标志仍会被忽略。Libffi 使用编译器响应文件，使字面定义能够在 configure、递归 Make 和 libtool 过程中得以保留。响应文件路径不得需要 shell 引号。其 Autoconf 配方无法保留包含空白字符的标志；这类标志会被拒绝。对于 libffi，声明的归档器和 ranlib 路径不得需要 shell 引号。请显式指定目标以及现有的编译器、CMake、make、pkg-config 和 shell 路径。它需要匹配的原生宿主：x64 或 ARM64 上的 GNU Linux、macOS 或 Windows MSVC。

在 macOS 上，请使用 `--deployment-target` 指定现有的发布部署目标；不能以宿主操作系统版本作为默认值。Windows 需要常规的 Visual Studio SDK 环境、Cygwin GNU make、上游 libffi 所需的 bash/cygpath 和 Automake 1.18 标准 `ar-lib`、原生 Windows pkgconf，以及指向 NMake 的 `--bootstrap-make`。该配方不会安装这些构建前置条件，也不会给上游源码打补丁。可选的 `--windows-build-inputs <json>` 参数记录对以下各项的显式选择：上述工具、特定目标的 MSVC 汇编器、链接器、库管理器、检查器、Windows SDK 资源/清单工具、Python，以及 include/library 根目录。现有的私有 CI 驱动程序会根据其预置的 VS/Cygwin 环境提供此输入。在此模式下，配方会检查各具名工具是否解析到所选文件，将 MSVC 置于 Cygwin 的另一个 `link.exe` 之前，并排除无关的继承 PATH 和 SDK 条目。确切的选择会保留在构建回执中。该 JSON 使用 `schemaVersion: 1`、`target`、`tools`（角色到绝对文件路径的映射）、`systemRoot`，以及由绝对目录组成的 `INCLUDE`/`LIB` 数组。CLI 工具参数必须与记录的选择一致。如果没有此参数，独立配方会继续使用常规的 Visual Studio 环境。

这会选择已安装的输入；它不会对这些输入的支持文件计算哈希、对构建进行沙箱隔离、提供 Bazel Windows provider，也不会发布构建工具。这些仍需要完整声明的编译器/引导闭包，以及经批准的、可公开读取的输入。现有的私有 Cygwin 发布资源不能满足公开自行构建的访问需求。没有通过禁用任何 Windows 支持来掩盖这一缺口。私有 CI 引导过程会在使用前验证官方 Cygwin 安装程序和原生 pkgconf MSI 的哈希。它还会根据固定的归档哈希和成员哈希验证留存的 Cygwin 包快照，然后使用已签名的元数据离线安装。已安装的包/版本集合必须与快照清单完全一致。MSI 以管理方式解压到作业存储中，不进行系统安装。在 ARM64 上，Cygwin 在 x64 模拟下运行；编译器探测和产出的 DLL 仍必须匹配真实的原生目标。原生 pkgconf 会重定位 libffi 的 POSIX prefix 元数据；CI 会拒绝残留的 Cygwin 路径。这些是构建前置条件，不是随产品交付的运行时组件，也不能证明语音可用。

CMake 库使用相对的安装 runpath（Linux 上为 `$ORIGIN`，Mac 上为 `@loader_path`），在 Mac 上使用 `@rpath` 安装名称。Linux 的 Meson 链接使用 `$ORIGIN:$ORIGIN/..`，与 `lib/` 中的库和 `lib/gstreamer-1.0/` 中的插件相匹配。Mac 的 Meson 和 libffi 仍需要在打包时进行修正；这些选项并不会使每个 Mac 库在安装时都可重定位。

输出位于 `prefix/` 下，构建工具位于 `tools/` 下，日志位于它们旁边。`build-state.json` 记录已完成的命令和失败；只有当每个构建/安装命令都成功时，`built.json` 才会存在。失败的构建会保留其日志，重试时必须使用新的输出目录。CMake 编译器识别日志以及记录的工具/配置输入仍属于构建来源证明的一部分。

该配方禁用可选插件和 Meson 的回退依赖解析，并将 pkg-config 限制在此 prefix 内。只有系统 ABI 库/框架可以保持为外部依赖；运行时闭包检查必须对此进行独立验证。`//third_party/voice:build_inputs` 向 Bazel 公开该配方和源码输入。无论是此 filegroup，还是成功的 prefix 构建，都不能证明最终的 Cargo/Bazel 链接、安全的私有运行时加载，或已安装的、具备语音能力的 Codex 包。

## 私有 macOS 运行时投影

`macos_runtime.py --prefix <extracted-prefix> --receipts <native-ci-receipts> --target <macOS-triple> --output <fresh-directory>` 会先验证原生回执、源码清单、每个文件的摘要以及 Mach-O 架构，然后再投影七个显式插件及其声明的库依赖。它会移除 SDK 别名和构建机器的 runpath，将私有导入改写为相对于各自加载器的路径，并且只重新生成开发用的 ad-hoc 签名。输入不会被改动。输出必须是新的，且位于输入目录之外；失败时只会移除该新输出。`runtime.json` 记录源文件和转换后文件的标识。Xcode 的 `xcrun llvm-objdump` 检查 Mach-O 头和加载命令；准备程序读取其输出并强制执行包依赖策略，而不是自行解码二进制结构。`install_name_tool` 仍负责改写路径。`runtime.py` 负责共享的回执检查、依赖选择、经过验证的复制和清理；各平台负责自己的二进制格式和加载器更改。输出包含关系的判断使用文件系统标识，并且在转换前会再次检查所复制的字节，因此输入变化不会在无提示的情况下使源回执失效。

这是仅供开发使用的载荷，不是已签名的分发包，也不能证明音频行为。仅动态加载的依赖、原生辅助程序链接、LGPL 声明、生产签名/公证、Windows/Linux 加载以及安全批准，仍是单独的要求。投影过程不会启动任何麦克风、设备、插件扫描器或后端。请在 macOS 上使用 Python 3.12 或更高版本运行其原生重定位测试。

## 私有 GNU Linux 运行时准备

`linux_runtime.py` 接受相同的 prefix、receipts、target 和 output 参数。它直接读取有边界限制的 ELF64 头、段和动态表，并接受 x64/ARM64 GNU Linux 库。共享的 Python 协调器会选择七个插件及其声明的依赖，而不更改其字节。原生构建必须已产出相对于包的 runpath；较旧的绝对路径会被拒绝，并给出重新构建的指示。输出保留 `lib/gstreamer-1.0/`，使这些相对路径仍然有效。加载器 audit/filter 依赖和带路径的导入会被拒绝。原生测试需要 Python 3.12、C 编译器和 `patchelf`；后者用于构造格式错误的输入，准备过程中并不需要，也不会随运行时交付。输出仅供开发使用，使用宿主的 glibc，并不表明支持 musl 或最低 glibc 版本，也不表明具备仅动态加载依赖的闭包、辅助程序加载策略或可用的语音。

## 准备 Bazel 的原生构建输出

`bazel build //third_party/voice:native_runtime` 使用现有的平台检查和准备代码，准备所选的 Mac 或 GNU Linux prefix 归档。它会检查已完成的构建回执，记录当前工作区的构建提交，检查物理库，并准备经过验证的副本。这些回执描述构建输入和检查；它们不是签名，也不是发布批准。

这个手动目标需要与独立平台准备程序相同的宿主检查/签名工具。它不会链接 Rust、更改 Windows 构建、组装 CLI 包或启用语音。准备好的运行时是后续这些步骤的输入。

`native_sdk` 输出从同一个经过检查的构建中导出现有的开发 SDK。Unix Bazel Rust 绑定保留其上游 pkg-config 版本检查，并限制为此 SDK 和声明的 pkg-config 可执行文件。受支持的 `system-deps` 搜索路径覆盖会将链接指向 `native_link` 准备好的库；其 GStreamer 链接器标志覆盖会移除 SDK 的绝对 rpath。标准的 CcInfo 提供相对的 Bazel runpath 和显式的 runfiles。规范的 ABI 名称与开发别名保持在一起，包括传递的原生依赖。不使用宿主库回退，也不绕过版本探测。插件及其清单与这些相同的规范库一起导出；绑定和插件导入必须解析到每个库的同一个物理副本。Cargo 仍使用显式提供的 SDK；Windows MSVC 和最终安装的辅助程序加载器路径仍是单独的打包步骤。这不会启用语音。

## 私有 Windows 运行时准备

`windows_runtime.py` 对 x64/ARM64 MSVC 构建 prefix 接受相同的参数。MSVC 现有的 `dumpbin` 读取 PE 头、依赖和导出；Python 适配器应用包策略，而不遍历二进制结构。它检查有边界限制的 PE32+ 导入表，使用不区分大小写的 DLL 标识，并将七个插件及其声明的依赖复制到一个私有的 `bin/` 目录中，而不更改 DLL 字节。延迟导入、托管 DLL 和转发导出不受支持，会被拒绝。原生测试需要 MSVC 和 Python 3.12；它们仅使用 DLL 目录和 System32 搜索标志加载移动后的 DLL。此开发载荷要求已安装 Windows Universal CRT 和匹配的 Microsoft Visual C++ 运行时（`VCRUNTIME140.dll`）。后者并不是保证存在的操作系统组件。发布时的再分发/许可、Authenticode 策略和实际的辅助程序加载仍是单独的要求；此脚本不会安装或再分发 Microsoft 运行时文件，也不会启用语音。
# Windows Bazel 输入和操作

具名目标 `native_prefix_windows_{x86_64,aarch64}`、`native_runtime_windows_{x86_64,aarch64}` 和 `native_link_windows_{x86_64,aarch64}` 使用现有的原生配方、运行时检查和 SDK 导出。这些目标仅限 MSVC。它们需要在架构匹配的 Windows 上原生执行；它们不是交叉构建。通用的 Rust 使用者别名会在这些输入之后单独接入。

请显式提供完整的已安装 Cygwin/pkgconf 仓库。对于公开的 Windows 构建，`.github/scripts/setup-voice-windows.ps1 -Target x86_64-pc-windows-msvc -SnapshotArchive <path>`（在 codex-internal 中位于 `public/` 下）会验证固定的归档以及每个输入的大小和 SHA-512 摘要，然后根据其已签名的元数据运行离线安装程序。ARM64 使用 `aarch64-pc-windows-msvc`，并在模拟下使用相同的 Cygwin x64 工具。已安装的工具目录树保留在 CI 临时目录中，绝不会添加到 Codex 包中。上游镜像的已签名元数据会随时间变化，因此必须单独提供归档的快照。私有 CI 会根据其现有的固定归档验证这个公开的引导过程。公开发布 CI 从 `voice-cygwin-snapshot.json` 所指定的公开 `openai/codex` 发布中获取相同的、哈希固定的构建输入。该发布还以 `cygwin-build-sources.tar` 提供相应的上游源码归档，并单独固定其大小和 SHA-256。这些 Cygwin 工具只在构建运行器上运行；两个归档都不包含在用户的 Codex 包中。

默认的 `windows_installed_tools` 标签设置为空，如果某个 Windows 操作需要它，则会失败。这使普通的公开依赖查询不依赖于私有预置；它不会在无提示的情况下从所请求的 Windows 构建中省略工具。该模块不会下载已安装的目录树，也不会接受编译器许可证。

完成预置后，原生 PowerShell 调用如下：

```powershell
$hostArch = $env:PROCESSOR_ARCHITEW6432
if (-not $hostArch) { $hostArch = $env:PROCESSOR_ARCHITECTURE }
bazel build //third_party/voice:native_link_windows_x86_64 `
  --platforms=//:local_windows_msvc `
  --inject_repository="voice_windows_tools=$env:VOICE_WINDOWS_BAZEL_REPOSITORY" `
  --//third_party/voice:windows_installed_tools=@voice_windows_tools//:tools `
  --action_env="SystemRoot=$env:SystemRoot" --host_action_env="SystemRoot=$env:SystemRoot" `
  --action_env="PROCESSOR_ARCHITECTURE=$hostArch" --host_action_env="PROCESSOR_ARCHITECTURE=$hostArch"
```

在原生 ARM64 Windows 上请使用 `native_link_windows_aarch64`。现有的 MSVC 许可证接受要求仍然适用。`SystemRoot` 必须是固定的操作值，而不是继承形式 `--action_env=SystemRoot`；Bazel 分析无法检查该继承值。该操作会验证 Windows 命令目录，并根据声明的输入（而不是开发者的 PATH 条目）构造其工具搜索路径。

编译器、SDK、Python 和 CMake 输入使用现有的固定仓库。在 ARM64 上，CMake 和 Cygwin 在模拟下以 x64 执行；编译器、SDK 工具、Python 和 pkgconf 与原生架构匹配。完整的支持文件、include 文件和库文件均已声明，已安装的入口点必须匹配所提供的目标/架构清单，并属于该声明的目录树。这并不会使调用方提供的文件成为经过身份验证的输入：该责任仍由预置过程承担。这些构建工具绝不能进入交付的 Codex 包。

Windows 链接输入将 SDK 导入库与相应的已准备 DLL 配对。DLL、插件和回执仍位于常规的 native-link runfiles 布局下；Windows 不会收到 ELF 或 Mach-O 的运行时搜索标志。在确立完整的 Windows 语音支持之前，此能力仍需要真实的原生 x64/ARM64 Bazel 执行和使用者验证。现有的直接原生配方在 Windows 上通过，并不能证明这条新的 Bazel 输入和执行路径可行。
