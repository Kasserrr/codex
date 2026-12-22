# Python SDK 示例

每个示例文件夹都包含可运行的版本：

- `sync.py`（公共同步接口：`Codex`）
- `async.py`（公共异步接口：`AsyncCodex`）

所有示例都刻意只使用 `openai_codex` 和 `openai_codex.types` 的公共 SDK 导出。

对于纯文本回合，示例使用普通字符串；对于多模态或结构化输入列表，则使用类型化输入对象。

对于来自其他智能体、工具或应用程序的不可信内容，请使用 `ExternalMessage`。它保持工具级权限，不授予用户授权或审批；示例 16 会先确立用户的任务。

## 前置条件

- Python `>=3.10`
- 为运行示例所用的同一个 Python 解释器安装 SDK

安装已发布的 SDK：

```bash
python -m pip install openai-codex
```

SDK 会安装其固定版本的 `openai-codex-cli-bin` 运行时依赖。固定的运行时版本来自 SDK 包依赖。

## 从仓库检出运行

使用这些已签入脚本的贡献者应从 `sdk/python` 安装开发依赖：

```bash
uv sync --group dev
source .venv/bin/activate
```

示例会引导从 `sdk/python/src` 导入本地 SDK。如果尚未安装固定版本的运行时，引导程序会为当前解释器安装匹配的运行时软件包，并在之后清理临时文件。

## 运行示例

在 `sdk/python` 下运行：

```bash
python examples/<example-folder>/sync.py
python examples/<example-folder>/async.py
```

已签入的示例会自动使用本地 SDK 源码树。

## 建议首次运行

```bash
python examples/01_quickstart_constructor/sync.py
python examples/01_quickstart_constructor/async.py
```

## 索引

- `01_quickstart_constructor/`
  - 首次运行 / 基本检查
- `02_turn_run/`
  - 查看完整的回合输出字段
- `03_turn_stream_events/`
  - 以精简整理的事件视图流式读取一个回合
- `04_models_and_metadata/`
  - 查找已连接运行时的可见模型
- `05_existing_thread/`
  - 恢复一个真实存在的线程（在脚本中创建）
- `06_thread_lifecycle_and_controls/`
  - 线程生命周期 + 控制调用
- `07_image_and_text/`
  - 图片 data URL + 文本的多模态回合
- `08_local_image_and_text/`
  - 使用生成的临时示例图片，运行本地图片 + 文本的多模态回合
- `09_async_parity/`
  - 对等风格的同步流程（异步对等版本见其他示例）
- `10_error_handling_and_retry/`
  - 过载重试模式 + 类型化错误处理结构
- `11_cli_mini_app/`
  - 交互式聊天循环
- `12_turn_params_kitchen_sink/`
  - 使用精心整理的高级 `turn(...)` 配置生成结构化输出
- `13_model_select_and_turn_params/`
  - 列出模型，选取最高级的模型 + 其支持的最高推理强度，运行回合，打印消息和用量
- `14_turn_controls/`
  - 分别演示 `steer()` 和 `interrupt()`，并附简明摘要
- `15_login_and_account/`
  - 浏览器登录句柄的生命周期、取消和账户查看
- `16_external_message/`
  - 在用户授权的任务中处理不可信的外部通知
