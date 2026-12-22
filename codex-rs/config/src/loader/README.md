# `codex-config` 加载器

该模块是**加载和描述 Codex 配置层**的规范位置（配置层包括用户配置、CLI/会话覆盖项、云端管理的配置、受管配置，以及由 MDM 管理的偏好设置），并产出：

- 一份**有效的合并后** TOML 配置。
- **每个键的来源**元数据（对于给定的键，由哪一层“胜出”）。
- **每一层的版本**（稳定指纹），用于乐观并发控制 / 冲突检测。

## 公开接口

从 `codex_config::loader` 导出：

- `load_config_layers_state(fs, codex_home, cwd_opt, cli_overrides, options, thread_config_loader) -> ConfigLayerStack`
- `ConfigLayerStack`
  - `effective_config() -> toml::Value`
  - `origins() -> HashMap<String, ConfigLayerMetadata>`
  - `layers_high_to_low() -> impl Iterator<Item = &ConfigLayerEntry>`
  - `with_user_config(user_config) -> ConfigLayerStack`
- `ConfigLayerEntry`（单个层的 `{name, config, version, disabled_reason}`；`name` 携带来源元数据）
- `ConfigLoadOptions`（面向用户的加载行为，例如严格配置校验）
- `LoaderOverrides`（用于受管配置来源的测试/覆盖 hook）
- `merge_toml_values(base, overlay)`（在其他地方也会用到的公开辅助函数）

## 分层模型

优先级为**上方覆盖下方**：

1. `LegacyManagedConfigTomlFromMdm`（由 MDM 下发的 `managed_config.toml`，正在逐步淘汰）
2. `LegacyManagedConfigTomlFromFile`（`managed_config.toml`，正在逐步淘汰）
3. `SessionFlags`（CLI 覆盖项，以点分路径 TOML 写入的方式应用）
4. `Project` 配置（`.codex/config.toml`）
5. `User` 配置档案的配置（如果存在）
6. `User` 配置（`config.toml`）
7. `EnterpriseManaged` 云端管理的配置包层
8. `System` 配置（`/etc/codex/config.toml` 或 Windows 系统配置路径）

`ConfigLayerStack` 在内部以相反的顺序存储各层：优先级最低的在前，最高的在后，因此折叠合并时，后面的层会覆盖前面的层。由 `thread_config_loader` 提供的线程配置条目会按照其转换后的 `ConfigLayerSource` 优先级插入。

项目根目录发现和项目信任使用适用的非项目层，包括处于正常优先级的旧版受管文件和 MDM 配置。在最终的层栈中，受管层仍位于项目层和会话层之上。执行器本地读取使用其自身的系统、基础用户和旧版受管来源；不包括云端配置、所选的配置档案或会话标志。

带有 `disabled_reason` 的层仍会向 UI 展示，但在计算有效配置和来源元数据时会被忽略。`ConfigLayerStack::effective_config()` 实现的就是这一行为。

## 典型用法

大多数调用方需要的是有效配置及其元数据：

```rust
use codex_config::LoaderOverrides;
use codex_config::NoopThreadConfigLoader;
use codex_config::loader::load_config_layers_state;
use codex_exec_server::LOCAL_FS;
use codex_utils_absolute_path::AbsolutePathBuf;
use toml::Value as TomlValue;

let cli_overrides: Vec<(String, TomlValue)> = Vec::new();
let cwd = AbsolutePathBuf::current_dir()?;
let layers = load_config_layers_state(
    LOCAL_FS.as_ref(),
    &codex_home,
    Some(cwd),
    &cli_overrides,
    LoaderOverrides::default(),
    &NoopThreadConfigLoader,
).await?;

let effective = layers.effective_config();
let origins = layers.origins();
let layers_for_ui = layers.layers_high_to_low().collect::<Vec<_>>();
```

## 内部布局

实现按关注点拆分：

- `state.rs`：公开类型（`ConfigLayerEntry`、`ConfigLayerStack`）+ 合并/来源相关的便捷方法。
- `layer_io.rs`：读取 `config.toml`、受管配置和受管偏好设置等输入。
- `project_discovery.rs`：供项目根目录发现和信任发现共用的受管配置组合逻辑。
- `overrides.rs`：CLI 点分路径覆盖项 → TOML“会话标志”层。
- `merge.rs`：递归 TOML 合并。
- `fingerprint.rs`：稳定的逐层哈希计算和逐键来源遍历。
- `macos.rs`：受管偏好设置集成（仅限 macOS）。
