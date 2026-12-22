<!-- zh-mirror source=codex-rs/skills/src/assets/samples/match-settings-to-the-task/SKILL.md blob=b44327777647dd271354bdffa4484cfc83617293 -->

---
name: match-settings-to-the-task
description: 调整你自己的 Codex 设置以匹配任务。当用户要求更改设置，或其在深度、速度、成本或并行工作方面的目标可能需要更改设置时使用。
---

对照任务检查 `tools.codex_settings__list({})`。如果你的设置合适，就跳过建议。如果所请求的更改不可用，说明情况并继续。

在深度与速度之间权衡。只计算需要同时运行的任务。当用户只要求给出计划时，提供更改建议，但不启动 worker。

对于用户请求的更改或明显的不匹配，在进度更新中说明其好处和坏处。在一次调用中只提议所需的 `updatable` 字段。让表单来解释各个选项。如与所请求的持续时间有任何不符，要明确指出。

```js
const reply = tools.codex_settings__update(changes);
await yield_control();
text(await reply);
```

继续工作。用 `wait` 收取结果。尊重用户的拒绝。报告更改了什么、持续多久以及是否已保存。
