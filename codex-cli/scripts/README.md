# npm 发布

使用仓库根目录下的暂存辅助脚本为某个版本生成 npm tarball。例如，要为版本 `0.6.0` 暂存 CLI、responses 代理和 SDK 包：

```bash
./scripts/stage_npm_packages.py \
  --release-version 0.6.0 \
  --package codex \
  --package codex-responses-api-proxy \
  --package codex-sdk
```

该命令会下载所需的原生包归档产物，为每个包填充 `vendor/`，并将 tarball 写入 `dist/npm/`。

提供 `--package codex` 时，暂存辅助脚本会构建轻量的 `@openai/codex` 元包，以及所有平台原生的 `@openai/codex` 变体；这些变体随后会以平台特定的 dist-tag 发布。

npm 变体省略了独立的 `codex-exec-server` 可执行文件及其 `execServer` 清单条目，以使上传内容不超过 npm 的包大小限制。它们仍通过 CLI、code-mode 宿主和平台沙箱辅助程序保留 `codex exec-server`。规范发布归档保留独立执行器；npm 暂存只改动包副本。

直接调用 `build_npm_package.py` 对调试特定包仍然有用，但原生包要求 `--vendor-src` 指向预先填充好的 `vendor/` 目录树。发布打包应使用 `scripts/stage_npm_packages.py`
