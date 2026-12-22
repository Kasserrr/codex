<!-- zh-mirror source=codex-rs/skills/src/assets/samples/skill-installer/SKILL.md blob=030135b6e015f3c4b9976d80f4f46dbd8487b016 -->

---
name: skill-installer
description: 从精选列表或 GitHub 仓库路径将 Codex skill 安装到 $CODEX_HOME/skills。当用户要求列出可安装的 skill、安装精选 skill，或从其他仓库（包括私有仓库）安装 skill 时使用。
metadata:
  short-description: 从 openai/skills 或其他仓库安装精选 skill
---

# Skill 安装器

帮助安装 skill。默认情况下，这些 skill 来自 https://github.com/openai/skills/tree/main/skills/.curated ，但用户也可以提供其他位置。实验性 skill 位于 https://github.com/openai/skills/tree/main/skills/.experimental ，可以用同样的方式安装。

根据任务使用辅助脚本：
- 当用户询问有哪些可用的 skill，或用户使用此 skill 但未指明要做什么时，列出 skill。默认列出 `.curated`，但当用户询问实验性 skill 时，你可以传入 `--path skills/.experimental`。
- 当用户提供 skill 名称时，从精选列表安装。
- 当用户提供 GitHub 仓库/路径（包括私有仓库）时，从其他仓库安装。

使用辅助脚本安装 skill。

## 沟通

列出 skill 时，根据用户请求的上下文，大致按如下形式输出。如果用户询问实验性 skill，则从 `.experimental` 而不是 `.curated` 列出，并相应标注来源：
"""
来自 {repo} 的 skill：
1. skill-1
2. skill-2（已安装）
3. ...
你想安装哪些？
"""

安装 skill 后，告诉用户该 skill 将在其下一个回合可用。

## 脚本

所有这些脚本都使用网络，因此在沙箱中运行时，请在运行它们时请求提权。

- `scripts/list-skills.py`（打印带有已安装标注的 skill 列表）
- `scripts/list-skills.py --format json`
- 示例（实验性列表）：`scripts/list-skills.py --path skills/.experimental`
- `scripts/install-skill-from-github.py --repo <owner>/<repo> --path <path/to/skill> [<path/to/skill> ...]`
- `scripts/install-skill-from-github.py --url https://github.com/<owner>/<repo>/tree/<ref>/<path>`
- 示例（实验性 skill）：`scripts/install-skill-from-github.py --repo openai/skills --path skills/.experimental/<skill-name>`

## 行为与选项

- 对于公开的 GitHub 仓库，默认直接下载。
- 如果下载因身份验证/权限错误而失败，则回退到 git 稀疏检出。
- 如果目标 skill 目录已存在，则中止。
- 安装到 `$CODEX_HOME/skills/<skill-name>`（默认为 `~/.codex/skills`）。
- 多个 `--path` 值会在一次运行中安装多个 skill，除非提供了 `--name`，否则每个 skill 均以路径的 basename 命名。
- 选项：`--ref <ref>`（默认 `main`）、`--dest <path>`、`--method auto|download|git`。

## 说明

- 精选列表通过 GitHub API 从 `https://github.com/openai/skills/tree/main/skills/.curated` 获取。如果不可用，说明错误并退出。
- 可以通过现有的 git 凭据，或用于下载的可选 `GITHUB_TOKEN`/`GH_TOKEN` 访问私有 GitHub 仓库。
- git 回退先尝试 HTTPS，然后尝试 SSH。
- https://github.com/openai/skills/tree/main/skills/.system 中的 skill 是预装的，因此无需帮助用户安装它们。如果用户询问，只需说明这一点。如果用户坚持，你可以下载并覆盖。
- 已安装标注来自 `$CODEX_HOME/skills`。
