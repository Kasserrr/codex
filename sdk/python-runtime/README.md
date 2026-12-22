# 用于 Python SDK 的 Codex CLI 运行时

平台专用的运行时软件包，供已发布的 `openai-codex` 使用。

此软件包在发布过程中暂存生成，使 SDK 可以固定到确切的 Codex CLI 版本，而无需将各平台的二进制文件签入仓库。

`openai-codex-cli-bin` 刻意仅以 wheel 形式提供。不要为此软件包构建或发布 sdist。
