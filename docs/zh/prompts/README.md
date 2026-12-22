# 提示词中文对照

这里是仓库内模型提示词、工具说明和内置 skill 的中文译文，目录结构与英文原文一致。

- **仅供阅读**：程序只加载英文原文，修改这里的文件不会影响运行行为。
- **以英文为准**：译文与原文有出入时，以原文为准。占位符、XML 标签和要求模型逐字输出的字符串保留英文。
- **范围**：只包含 `.md` 文件。还有一部分提示词直接写在 Rust 源码里，不在此列。

每个译文开头都记录了原文的 git blob ID。检查哪些译文已过期：

```shell
python3 scripts/check_zh_prompts.py
```

更新译文后刷新标记：

```shell
python3 scripts/check_zh_prompts.py --stamp <原文路径>
```

## 模型基础指令

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/core/gpt-5.1-codex-max_prompt.md](codex-rs/core/gpt-5.1-codex-max_prompt.md) | [原文](../../../codex-rs/core/gpt-5.1-codex-max_prompt.md) |
| [codex-rs/core/gpt-5.2-codex_prompt.md](codex-rs/core/gpt-5.2-codex_prompt.md) | [原文](../../../codex-rs/core/gpt-5.2-codex_prompt.md) |
| [codex-rs/core/gpt_5_1_prompt.md](codex-rs/core/gpt_5_1_prompt.md) | [原文](../../../codex-rs/core/gpt_5_1_prompt.md) |
| [codex-rs/core/gpt_5_2_prompt.md](codex-rs/core/gpt_5_2_prompt.md) | [原文](../../../codex-rs/core/gpt_5_2_prompt.md) |
| [codex-rs/core/gpt_5_codex_prompt.md](codex-rs/core/gpt_5_codex_prompt.md) | [原文](../../../codex-rs/core/gpt_5_codex_prompt.md) |
| [codex-rs/models-manager/prompt.md](codex-rs/models-manager/prompt.md) | [原文](../../../codex-rs/models-manager/prompt.md) |
| [codex-rs/protocol/src/prompts/base_instructions/default.md](codex-rs/protocol/src/prompts/base_instructions/default.md) | [原文](../../../codex-rs/protocol/src/prompts/base_instructions/default.md) |

## Guardian 安全审查

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/prompts/templates/guardian/classifier_instructions.md](codex-rs/prompts/templates/guardian/classifier_instructions.md) | [原文](../../../codex-rs/prompts/templates/guardian/classifier_instructions.md) |
| [codex-rs/prompts/templates/guardian/node_repl_policy.md](codex-rs/prompts/templates/guardian/node_repl_policy.md) | [原文](../../../codex-rs/prompts/templates/guardian/node_repl_policy.md) |
| [codex-rs/prompts/templates/guardian/policy.md](codex-rs/prompts/templates/guardian/policy.md) | [原文](../../../codex-rs/prompts/templates/guardian/policy.md) |
| [codex-rs/prompts/templates/guardian/policy_template.md](codex-rs/prompts/templates/guardian/policy_template.md) | [原文](../../../codex-rs/prompts/templates/guardian/policy_template.md) |

## 权限与审批

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/prompts/templates/permissions/approval_policy/never.md](codex-rs/prompts/templates/permissions/approval_policy/never.md) | [原文](../../../codex-rs/prompts/templates/permissions/approval_policy/never.md) |
| [codex-rs/prompts/templates/permissions/approval_policy/never_full_access.md](codex-rs/prompts/templates/permissions/approval_policy/never_full_access.md) | [原文](../../../codex-rs/prompts/templates/permissions/approval_policy/never_full_access.md) |
| [codex-rs/prompts/templates/permissions/approval_policy/on_request.md](codex-rs/prompts/templates/permissions/approval_policy/on_request.md) | [原文](../../../codex-rs/prompts/templates/permissions/approval_policy/on_request.md) |
| [codex-rs/prompts/templates/permissions/approval_policy/on_request_rule_request_permission.md](codex-rs/prompts/templates/permissions/approval_policy/on_request_rule_request_permission.md) | [原文](../../../codex-rs/prompts/templates/permissions/approval_policy/on_request_rule_request_permission.md) |
| [codex-rs/prompts/templates/permissions/approval_policy/unless_trusted.md](codex-rs/prompts/templates/permissions/approval_policy/unless_trusted.md) | [原文](../../../codex-rs/prompts/templates/permissions/approval_policy/unless_trusted.md) |
| [codex-rs/prompts/templates/permissions/approved_prefixes.md](codex-rs/prompts/templates/permissions/approved_prefixes.md) | [原文](../../../codex-rs/prompts/templates/permissions/approved_prefixes.md) |
| [codex-rs/prompts/templates/permissions/sandbox_mode/danger_full_access.md](codex-rs/prompts/templates/permissions/sandbox_mode/danger_full_access.md) | [原文](../../../codex-rs/prompts/templates/permissions/sandbox_mode/danger_full_access.md) |
| [codex-rs/prompts/templates/permissions/sandbox_mode/read_only.md](codex-rs/prompts/templates/permissions/sandbox_mode/read_only.md) | [原文](../../../codex-rs/prompts/templates/permissions/sandbox_mode/read_only.md) |
| [codex-rs/prompts/templates/permissions/sandbox_mode/workspace_write.md](codex-rs/prompts/templates/permissions/sandbox_mode/workspace_write.md) | [原文](../../../codex-rs/prompts/templates/permissions/sandbox_mode/workspace_write.md) |

## 压缩、审查、实时语音与持续模式

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/core/templates/review/history_message_completed.md](codex-rs/core/templates/review/history_message_completed.md) | [原文](../../../codex-rs/core/templates/review/history_message_completed.md) |
| [codex-rs/core/templates/review/history_message_interrupted.md](codex-rs/core/templates/review/history_message_interrupted.md) | [原文](../../../codex-rs/core/templates/review/history_message_interrupted.md) |
| [codex-rs/prompts/templates/compact/prompt.md](codex-rs/prompts/templates/compact/prompt.md) | [原文](../../../codex-rs/prompts/templates/compact/prompt.md) |
| [codex-rs/prompts/templates/compact/summary_prefix.md](codex-rs/prompts/templates/compact/summary_prefix.md) | [原文](../../../codex-rs/prompts/templates/compact/summary_prefix.md) |
| [codex-rs/prompts/templates/persistent_mode.md](codex-rs/prompts/templates/persistent_mode.md) | [原文](../../../codex-rs/prompts/templates/persistent_mode.md) |
| [codex-rs/prompts/templates/realtime/backend_prompt.md](codex-rs/prompts/templates/realtime/backend_prompt.md) | [原文](../../../codex-rs/prompts/templates/realtime/backend_prompt.md) |
| [codex-rs/prompts/templates/realtime/realtime_end.md](codex-rs/prompts/templates/realtime/realtime_end.md) | [原文](../../../codex-rs/prompts/templates/realtime/realtime_end.md) |
| [codex-rs/prompts/templates/realtime/realtime_start.md](codex-rs/prompts/templates/realtime/realtime_start.md) | [原文](../../../codex-rs/prompts/templates/realtime/realtime_start.md) |
| [codex-rs/prompts/templates/review/rubric.md](codex-rs/prompts/templates/review/rubric.md) | [原文](../../../codex-rs/prompts/templates/review/rubric.md) |

## 协作与智能体编排

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/collaboration-mode-templates/templates/default.md](codex-rs/collaboration-mode-templates/templates/default.md) | [原文](../../../codex-rs/collaboration-mode-templates/templates/default.md) |
| [codex-rs/collaboration-mode-templates/templates/plan.md](codex-rs/collaboration-mode-templates/templates/plan.md) | [原文](../../../codex-rs/collaboration-mode-templates/templates/plan.md) |
| [codex-rs/core/templates/agents/orchestrator.md](codex-rs/core/templates/agents/orchestrator.md) | [原文](../../../codex-rs/core/templates/agents/orchestrator.md) |
| [codex-rs/core/templates/collab/experimental_prompt.md](codex-rs/core/templates/collab/experimental_prompt.md) | [原文](../../../codex-rs/core/templates/collab/experimental_prompt.md) |

## 记忆

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/ext/memories/templates/memories/read_path.md](codex-rs/ext/memories/templates/memories/read_path.md) | [原文](../../../codex-rs/ext/memories/templates/memories/read_path.md) |
| [codex-rs/ext/memories/templates/memories/read_path_v2.md](codex-rs/ext/memories/templates/memories/read_path_v2.md) | [原文](../../../codex-rs/ext/memories/templates/memories/read_path_v2.md) |
| [codex-rs/memories/write/templates/extensions/ad_hoc/instructions.md](codex-rs/memories/write/templates/extensions/ad_hoc/instructions.md) | [原文](../../../codex-rs/memories/write/templates/extensions/ad_hoc/instructions.md) |
| [codex-rs/memories/write/templates/memories/consolidation.md](codex-rs/memories/write/templates/memories/consolidation.md) | [原文](../../../codex-rs/memories/write/templates/memories/consolidation.md) |
| [codex-rs/memories/write/templates/memories/consolidation_v2.md](codex-rs/memories/write/templates/memories/consolidation_v2.md) | [原文](../../../codex-rs/memories/write/templates/memories/consolidation_v2.md) |
| [codex-rs/memories/write/templates/memories/stage_one_input.md](codex-rs/memories/write/templates/memories/stage_one_input.md) | [原文](../../../codex-rs/memories/write/templates/memories/stage_one_input.md) |
| [codex-rs/memories/write/templates/memories/stage_one_input_v2.md](codex-rs/memories/write/templates/memories/stage_one_input_v2.md) | [原文](../../../codex-rs/memories/write/templates/memories/stage_one_input_v2.md) |
| [codex-rs/memories/write/templates/memories/stage_one_system.md](codex-rs/memories/write/templates/memories/stage_one_system.md) | [原文](../../../codex-rs/memories/write/templates/memories/stage_one_system.md) |
| [codex-rs/memories/write/templates/memories/stage_one_system_v2.md](codex-rs/memories/write/templates/memories/stage_one_system_v2.md) | [原文](../../../codex-rs/memories/write/templates/memories/stage_one_system_v2.md) |

## 目标（goal）

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/ext/goal/templates/goals/budget_limit.md](codex-rs/ext/goal/templates/goals/budget_limit.md) | [原文](../../../codex-rs/ext/goal/templates/goals/budget_limit.md) |
| [codex-rs/ext/goal/templates/goals/continuation.md](codex-rs/ext/goal/templates/goals/continuation.md) | [原文](../../../codex-rs/ext/goal/templates/goals/continuation.md) |
| [codex-rs/ext/goal/templates/goals/objective_updated.md](codex-rs/ext/goal/templates/goals/objective_updated.md) | [原文](../../../codex-rs/ext/goal/templates/goals/objective_updated.md) |

## 工具说明

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/core/templates/search_tool/request_plugin_install_description.md](codex-rs/core/templates/search_tool/request_plugin_install_description.md) | [原文](../../../codex-rs/core/templates/search_tool/request_plugin_install_description.md) |
| [codex-rs/core/templates/search_tool/tool_description.md](codex-rs/core/templates/search_tool/tool_description.md) | [原文](../../../codex-rs/core/templates/search_tool/tool_description.md) |
| [codex-rs/ext/image-generation/imagegen_description.md](codex-rs/ext/image-generation/imagegen_description.md) | [原文](../../../codex-rs/ext/image-generation/imagegen_description.md) |
| [codex-rs/ext/image-generation/imagegen_gif_description.md](codex-rs/ext/image-generation/imagegen_gif_description.md) | [原文](../../../codex-rs/ext/image-generation/imagegen_gif_description.md) |
| [codex-rs/ext/web-search/web_run_compact_description.md](codex-rs/ext/web-search/web_run_compact_description.md) | [原文](../../../codex-rs/ext/web-search/web_run_compact_description.md) |
| [codex-rs/ext/web-search/web_run_description.md](codex-rs/ext/web-search/web_run_description.md) | [原文](../../../codex-rs/ext/web-search/web_run_description.md) |

## 内置 skill

| 中文 | 英文原文 |
| --- | --- |
| [codex-rs/skills/src/assets/samples/create-statusline/SKILL.md](codex-rs/skills/src/assets/samples/create-statusline/SKILL.md) | [原文](../../../codex-rs/skills/src/assets/samples/create-statusline/SKILL.md) |
| [codex-rs/skills/src/assets/samples/imagegen/SKILL.md](codex-rs/skills/src/assets/samples/imagegen/SKILL.md) | [原文](../../../codex-rs/skills/src/assets/samples/imagegen/SKILL.md) |
| [codex-rs/skills/src/assets/samples/imagegen/references/cli.md](codex-rs/skills/src/assets/samples/imagegen/references/cli.md) | [原文](../../../codex-rs/skills/src/assets/samples/imagegen/references/cli.md) |
| [codex-rs/skills/src/assets/samples/imagegen/references/codex-network.md](codex-rs/skills/src/assets/samples/imagegen/references/codex-network.md) | [原文](../../../codex-rs/skills/src/assets/samples/imagegen/references/codex-network.md) |
| [codex-rs/skills/src/assets/samples/imagegen/references/image-api.md](codex-rs/skills/src/assets/samples/imagegen/references/image-api.md) | [原文](../../../codex-rs/skills/src/assets/samples/imagegen/references/image-api.md) |
| [codex-rs/skills/src/assets/samples/imagegen/references/prompting.md](codex-rs/skills/src/assets/samples/imagegen/references/prompting.md) | [原文](../../../codex-rs/skills/src/assets/samples/imagegen/references/prompting.md) |
| [codex-rs/skills/src/assets/samples/imagegen/references/sample-prompts.md](codex-rs/skills/src/assets/samples/imagegen/references/sample-prompts.md) | [原文](../../../codex-rs/skills/src/assets/samples/imagegen/references/sample-prompts.md) |
| [codex-rs/skills/src/assets/samples/match-settings-to-the-task/SKILL.md](codex-rs/skills/src/assets/samples/match-settings-to-the-task/SKILL.md) | [原文](../../../codex-rs/skills/src/assets/samples/match-settings-to-the-task/SKILL.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/SKILL.md](codex-rs/skills/src/assets/samples/openai-docs/SKILL.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/SKILL.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/codex-self-knowledge.md](codex-rs/skills/src/assets/samples/openai-docs/references/codex-self-knowledge.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/codex-self-knowledge.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/latest-model.md](codex-rs/skills/src/assets/samples/openai-docs/references/latest-model.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/latest-model.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/mcp-diagnostics.md](codex-rs/skills/src/assets/samples/openai-docs/references/mcp-diagnostics.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/mcp-diagnostics.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/model-migration.md](codex-rs/skills/src/assets/samples/openai-docs/references/model-migration.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/model-migration.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/model-selection.md](codex-rs/skills/src/assets/samples/openai-docs/references/model-selection.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/model-selection.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/official-docs.md](codex-rs/skills/src/assets/samples/openai-docs/references/official-docs.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/official-docs.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/prompting-guide.md](codex-rs/skills/src/assets/samples/openai-docs/references/prompting-guide.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/prompting-guide.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/upgrade-guide.md](codex-rs/skills/src/assets/samples/openai-docs/references/upgrade-guide.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/upgrade-guide.md) |
| [codex-rs/skills/src/assets/samples/openai-docs/references/upgrading-to-gpt-6-astra.md](codex-rs/skills/src/assets/samples/openai-docs/references/upgrading-to-gpt-6-astra.md) | [原文](../../../codex-rs/skills/src/assets/samples/openai-docs/references/upgrading-to-gpt-6-astra.md) |
| [codex-rs/skills/src/assets/samples/review-agent/SKILL.md](codex-rs/skills/src/assets/samples/review-agent/SKILL.md) | [原文](../../../codex-rs/skills/src/assets/samples/review-agent/SKILL.md) |
| [codex-rs/skills/src/assets/samples/skill-creator/SKILL.md](codex-rs/skills/src/assets/samples/skill-creator/SKILL.md) | [原文](../../../codex-rs/skills/src/assets/samples/skill-creator/SKILL.md) |
| [codex-rs/skills/src/assets/samples/skill-creator/references/openai_yaml.md](codex-rs/skills/src/assets/samples/skill-creator/references/openai_yaml.md) | [原文](../../../codex-rs/skills/src/assets/samples/skill-creator/references/openai_yaml.md) |
| [codex-rs/skills/src/assets/samples/skill-installer/SKILL.md](codex-rs/skills/src/assets/samples/skill-installer/SKILL.md) | [原文](../../../codex-rs/skills/src/assets/samples/skill-installer/SKILL.md) |

## CI 与初始化

| 中文 | 英文原文 |
| --- | --- |
| [.github/codex/labels/codex-attempt.md](.github/codex/labels/codex-attempt.md) | [原文](../../../.github/codex/labels/codex-attempt.md) |
| [.github/codex/labels/codex-review.md](.github/codex/labels/codex-review.md) | [原文](../../../.github/codex/labels/codex-review.md) |
| [.github/codex/labels/codex-rust-review.md](.github/codex/labels/codex-rust-review.md) | [原文](../../../.github/codex/labels/codex-rust-review.md) |
| [.github/codex/labels/codex-triage.md](.github/codex/labels/codex-triage.md) | [原文](../../../.github/codex/labels/codex-triage.md) |
| [codex-rs/tui/assets/prompt_for_init_command.md](codex-rs/tui/assets/prompt_for_init_command.md) | [原文](../../../codex-rs/tui/assets/prompt_for_init_command.md) |
