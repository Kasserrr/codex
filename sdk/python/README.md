# OpenAI Codex Python SDK

构建能够启动 Codex 线程、运行回合、流式接收进度并控制工作区访问权限的 Python 应用。

## 安装

安装 SDK：

```bash
pip install openai-codex
```

## 快速开始

如果已有可用的 Codex 身份验证，SDK 会直接复用：

```python
from openai_codex import Codex

with Codex() as codex:
    thread = codex.thread_start()
    result = thread.run("Explain this repository in three bullets.")
    print(result.final_response)
```

`thread.run(...)` 返回一个 `TurnResult`，其中包含最终响应、收集到的条目和 token 用量。

## 身份验证

现有的 Codex 身份验证会自动复用。要显式启动 ChatGPT 浏览器登录：

```python
from openai_codex import Codex

with Codex() as codex:
    login = codex.login_chatgpt()
    print(login.auth_url)
    print(login.wait().success)
```

使用设备代码登录：

```python
with Codex() as codex:
    login = codex.login_chatgpt_device_code()
    print(login.verification_url, login.user_code)
    login.wait()
```

使用 API 密钥登录：

```python
with Codex() as codex:
    codex.login_api_key("sk-...")
```

## 内置帮助

使用 Python 标准的 `help(openai_codex)`、`help(Codex)` 或 `python -m pydoc openai_codex` 文档工具。

## 文档

- [入门指南](https://github.com/openai/codex/blob/main/sdk/python/docs/getting-started.md)
- [API 参考](https://github.com/openai/codex/blob/main/sdk/python/docs/api-reference.md)
- [不受信任的外部消息](https://github.com/openai/codex/blob/main/sdk/python/docs/api-reference.md#externalmessage)
- [常见问题](https://github.com/openai/codex/blob/main/sdk/python/docs/faq.md)
- [示例](https://github.com/openai/codex/blob/main/sdk/python/examples/README.md)

该包采用[仓库的 Apache License 2.0](https://github.com/openai/codex/blob/main/LICENSE) 授权。
