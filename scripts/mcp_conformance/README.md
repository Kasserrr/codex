# MCP 客户端一致性

本目录使用官方的 Model Context Protocol 客户端一致性套件测试实际的 Codex 可执行文件。它覆盖当前发布的旧版协议、中间版本 `2025-11-25` 和新版 `2026-07-28` 协议、localhost HTTP、stdio、OAuth，以及额外的传输和安全回归夹具。

官方上游套件固定为 `modelcontextprotocol/conformance@49103de6ed70804e940637bf3e9e29e4a3f54e64`。请使用仓库 `.nvmrc` 中的 Node.js 版本以及 Python 3.10 或更高版本。

## 运行一致性门禁

首先安装已冻结的工作区依赖并构建 Codex：

```bash
pnpm install --frozen-lockfile
cargo build --locked --manifest-path codex-rs/Cargo.toml -p codex-cli --bin codex
```

在已发布的 Codex 检出中，运行：

```bash
python3 scripts/mcp_conformance/run_codex_compliance.py \
  codex-rs/target/debug/codex \
  --conformance-cli node_modules/@modelcontextprotocol/conformance/dist/index.js \
  --baseline-report scripts/mcp_conformance/regression-baseline-v1.json \
  --report /tmp/codex-mcp-conformance.json
```

位置参数中的可执行文件也可以指向已构建好的 Codex 二进制文件。`--conformance-cli` 选用由 lockfile 安装的、版本确切的上游 JavaScript 运行器，而不是在测试期间下载不断变动的版本。

## 基线的含义

`regression-baseline-v1.json` 是一份经过评审的紧凑快照，记录了上游修订版本、必需的协议版本、HTTP 和 stdio 传输、已启用的新版特性、OAuth 覆盖范围，以及各个通过和失败检查的标识。

仅当满足以下条件时，门禁才会成功退出：

- 上游套件和新版特性与已提交的基线一致。
- 当前发布的旧版、中间版和新版协议确实经过了测试。
- 必需的 HTTP、stdio 和身份验证场景确实已运行。
- 之前通过的每项检查仍然通过。
- 没有新增失败的检查。

现有的已知失败在完整的 JSON 报告中仍然可见。具体而言，`success` 描述完整的上游一致性，`regressionGate.success` 描述“无新增回归”的合并门禁；门禁不会把现有失败重新标记为通过。

从一份经过评审的完整报告创建紧凑基线，无需再次访问上游套件：

```bash
python3 scripts/mcp_conformance/run_codex_compliance.py \
  /absolute/path/to/codex \
  --baseline-report /absolute/path/to/full-conformance-report.json \
  --extract-baseline /tmp/mcp-conformance-regression-baseline-v1.json
```

或者，在一次完整的一致性运行中添加 `--write-baseline /tmp/mcp-conformance-regression-baseline-v1.json`。请评审每一次基线变更；不要为了掩盖回归而重新生成基线。

## 运行生产评审者回归门禁

独立的评审者门禁会在当前发布、旧版和新版全部三种协议模式下测试真实的 Codex app-server。它覆盖 stdio 和 localhost HTTP、精确整数的工具与 elicitation schema、有界的多轮请求、格式错误的发现响应 ID、重复的分页游标、SSE 分帧与 keepalive，以及目录边界。在已发布的 Codex 检出中，运行：

```bash
python3 scripts/mcp_conformance/review_regressions.py \
  /absolute/path/to/codex \
  --mode all \
  --baseline-report scripts/mcp_conformance/review-regression-baseline-v1.json \
  --report /tmp/codex-mcp-review-regressions.json
```

一份源自 main 的完整基线记录了全部 186 个真实检查标识和全部 21 个必需用例。现有失败在完整报告中仍明确可见；`regressionGate.success: true` 表示没有新增失败或缺失的检查。改进记录在 `fixedChecks` 下。门禁绝不会把现有失败归类为通过的检查。

从一份经过评审的完整生产报告中提取紧凑、确定性的评审者基线，无需重新运行客户端：

```bash
python3 scripts/mcp_conformance/review_regressions.py \
  /absolute/path/to/codex \
  --baseline-report /absolute/path/to/full-review-regressions.json \
  --extract-baseline /tmp/review-regression-baseline-v1.json
```

请评审每一次基线更新。不要为了隐藏回归而重新生成基线。

## 运行夹具自测

```bash
env PYTEST_DISABLE_PLUGIN_AUTOLOAD=1 \
  python3 -m pytest -q scripts/mcp_conformance
```

## 运行必需的 SDK 集成

现有的必需 SDK 工作流会运行完整的 Python 夹具自测。其 TypeScript 作业会构建实际的 Codex 可执行文件，设置 `CODEX_EXEC_PATH`，安装固定版本的上游一致性运行器，并同时运行官方的带身份验证套件和独立的生产评审者回归矩阵。两个门禁都不能跳过。若要在本地复现这一针对性集成：

```bash
CODEX_EXEC_PATH=/absolute/path/to/codex \
  pnpm --filter @openai/codex-sdk test -- \
  --runInBand tests/mcpConformance.test.ts
```
