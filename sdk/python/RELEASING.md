# Python SDK 发布

稳定版 CLI 发布会在 `rust-release` 完成后触发 `python-sdk-cli-release.yml`。发布要求 `release` 作业成功，且已发布的稳定版中包含所有必需的运行时资源；无关的发布器失败（例如 winget）不会阻塞发布。下游工作流会检查发布标签是否仍指向该次运行的提交，从该修订版本构建 SDK 和运行时，然后先发布并验证所有运行时 wheel，再发布并验证 SDK。对于 CLI 版本 X，SDK 版本及其精确的运行时依赖版本均为 X。CLI 预发布版不会触发 Python 发布。该下游工作流失败不会阻塞 CLI 发布完成，也不会阻塞 `latest-alpha-cli`。

下游工作流必须存在于默认分支上，GitHub 才能触发它。CLI 发布修订版本必须包含 Python 构建脚本和生成的契约。它绝不会用默认分支上较新的 SDK 源码来替代。

要独立重试，请重新运行失败的下游作业，或手动触发 `python-sdk-cli-release.yml`，并将 `cli_run_id` 设置为 Rust 发布的 GitHub Actions 运行 ID。解析器会跨多次运行尝试检查实际生效的 release 作业，并再次验证相同的标签、提交和必需资源。已有的 PyPI 上传会被接受，但验证仍要求发布内容完整。如果需要更改已发布包的内容，请使用新版本。

启用发布之前，请在 PyPI 上将 `openai-codex` 和 `openai-codex-cli-bin` 都配置为信任：所有者 `openai`、仓库 `codex`、工作流 `python-sdk-cli-release.yml`、环境 `pypi`。GitHub 环境必须允许该工作流在默认分支上运行，因为 `workflow_run` 和手动触发使用的 ref 就是默认分支，尽管构建检出的是发布提交。这些 PyPI 和 GitHub 环境设置在仓库之外管理。

仍可通过 `python-v*` 标签和 `python-sdk-release.yml` 独立发布 SDK。稳定版 SDK 的版本必须与已签入的运行时固定版本一致；测试版 SDK（例如 `python-v0.1.0b1`）可以使用独立版本号的运行时。请为该手动工作流和 `python-runtime-release.yml` 保留现有的可信发布者条目。

请参阅 GitHub 的 [workflow_run 文档](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_run)和 PyPI 的[可信发布者设置](https://docs.pypi.org/trusted-publishers/adding-a-publisher/)。
