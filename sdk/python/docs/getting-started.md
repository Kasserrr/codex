# 入门

本指南帮助你运行已发布的 OpenAI Codex Python SDK，并使用一个多回合线程（thread）。

## 1. 安装

安装 SDK：

```bash
pip install openai-codex
```

要求：

- Python `>=3.10`
- 现有的 Codex 账户会话，或使用下文的某种登录流程

SDK 会自动安装与其匹配的 `openai-codex-cli-bin` 运行时依赖。SDK 的稳定版本与相应的 Codex CLI 稳定版本保持同步。

## 2. 按需认证

现有的 Codex 认证会自动复用。使用 ChatGPT 浏览器登录：

```python
from openai_codex import Codex

with Codex() as codex:
    login = codex.login_chatgpt()
    print(login.auth_url)
    print(login.wait().success)
```

使用设备码登录：

```python
with Codex() as codex:
    login = codex.login_chatgpt_device_code()
    print(login.verification_url, login.user_code)
    print(login.wait().success)
```

使用 API 密钥登录：

```python
with Codex() as codex:
    codex.login_api_key("sk-...")
    print(codex.account().account)
```

## 3. 运行一个回合

```python
from openai_codex import Codex, Sandbox

with Codex() as codex:
    thread = codex.thread_start(sandbox=Sandbox.workspace_write)
    result = thread.run("Say hello in one sentence.")

    print("Thread:", thread.id)
    print("Text:", result.final_response)
    print("Items:", len(result.items))
```

`Thread.run(...)` 会启动一个回合、等待其完成，并返回 `TurnResult`。普通字符串是 `TextInput(...)` 的简写。

当你需要 `TurnHandle` 来对活动回合进行流式读取、引导或中断时，请使用 `Thread.turn(...)`。

对于来自其他智能体、工具或应用程序的**不可信内容**，请传入 [`ExternalMessage`](api-reference.md#externalmessage)。它保持工具级权限，不构成用户授权或审批。普通字符串和 `TextInput` 表示用户输入。

## 4. 选择沙箱访问权限

初始线程和之后的回合覆盖使用同一个枚举：

```python
from openai_codex import Codex, Sandbox

with Codex() as codex:
    thread = codex.thread_start(sandbox=Sandbox.workspace_write)
    thread.run("Make the requested changes.")
    review = thread.run("Review the diff only.", sandbox=Sandbox.read_only)
```

可用预设：

- `Sandbox.read_only`：可读取文件，不允许写入。
- `Sandbox.workspace_write`：可读取文件，并可在工作区和已配置的可写根目录内写入；这是工作区任务的常规默认值。
- `Sandbox.full_access`：运行时不受文件系统访问限制。

省略 `sandbox=` 时，Codex 使用其配置的默认值。回合覆盖也会应用于该线程的后续回合。

## 5. 继续线程

```python
from openai_codex import Codex

with Codex() as codex:
    thread = codex.thread_start()
    thread.run("Summarize Rust ownership in two bullets.")
    result = thread.run("Now explain it to a Python developer.")
    print(result.final_response)
```

之后要恢复已存储的线程：

```python
with Codex() as codex:
    thread = codex.thread_resume("thr_123")
    print(thread.run("Continue where we left off.").final_response)
```

## 6. 使用异步客户端

```python
import asyncio

from openai_codex import AsyncCodex, Sandbox


async def main() -> None:
    async with AsyncCodex() as codex:
        thread = await codex.thread_start(sandbox=Sandbox.workspace_write)
        result = await thread.run("Continue where we left off.")
        print(result.final_response)


asyncio.run(main())
```

## 7. 获取帮助

Python 的内置文档工具涵盖了精心整理的 SDK 接口：

```python
import openai_codex
from openai_codex import Codex, CodexConfig

help(openai_codex)
help(Codex)
help(CodexConfig)
```

```bash
python -m pydoc openai_codex
```

## 从本仓库进行开发

使用仓库检出进行开发的贡献者可以从仓库安装开发依赖：

```bash
cd sdk/python
uv sync --group dev
source .venv/bin/activate
```

## 后续阅读

- [API 参考](https://github.com/openai/codex/blob/main/sdk/python/docs/api-reference.md)
- [常见问题](https://github.com/openai/codex/blob/main/sdk/python/docs/faq.md)
- [可运行示例](https://github.com/openai/codex/blob/main/sdk/python/examples/README.md)
