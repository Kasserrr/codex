# Codex SDK

将 Codex 智能体嵌入你的工作流和应用。

TypeScript SDK 封装了 `@openai/codex` 提供的 `codex` CLI。它会启动该 CLI，并通过 stdin/stdout 交换 JSONL 事件。

## 安装

```bash
npm install @openai/codex-sdk
```

需要 Node.js 18+。

## 快速入门

```typescript
import { Codex } from "@openai/codex-sdk";

const codex = new Codex();
const thread = codex.startThread();
const turn = await thread.run("Diagnose the test failure and propose a fix");

console.log(turn.finalResponse);
console.log(turn.items);
```

在同一个 `Thread` 实例上反复调用 `run()` 即可继续该对话。

```typescript
const nextTurn = await thread.run("Implement the fix");
```

### 流式响应

`run()` 会缓冲事件，直到回合结束。如果要对中间进展（工具调用、流式响应和文件变更通知）作出反应，请改用 `runStreamed()`，它返回一个产出结构化事件的异步生成器。

```typescript
const { events } = await thread.runStreamed("Diagnose the test failure and propose a fix");

for await (const event of events) {
  switch (event.type) {
    case "item.completed":
      console.log("item", event.item);
      break;
    case "turn.completed":
      console.log("usage", event.usage);
      break;
  }
}
```

### 结构化输出

Codex 智能体可以生成符合指定 schema 的 JSON 响应。可以在每个回合中以普通 JSON 对象的形式提供 schema。

```typescript
const schema = {
  type: "object",
  properties: {
    summary: { type: "string" },
    status: { type: "string", enum: ["ok", "action_required"] },
  },
  required: ["summary", "status"],
  additionalProperties: false,
} as const;

const turn = await thread.run("Summarize repository status", { outputSchema: schema });
console.log(turn.finalResponse);
```

你也可以使用 [`zod-to-json-schema`](https://www.npmjs.com/package/zod-to-json-schema) 包，并将 `target` 设置为 `"openAi"`，从 [Zod schema](https://github.com/colinhacks/zod) 创建 JSON schema。

```typescript
const schema = z.object({
  summary: z.string(),
  status: z.enum(["ok", "action_required"]),
});

const turn = await thread.run("Summarize repository status", {
  outputSchema: zodToJsonSchema(schema, { target: "openAi" }),
});
console.log(turn.finalResponse);
```

### 附加图片

需要在文本之外附带图片时，请提供结构化的输入条目。文本条目会拼接成最终的提示词，图片条目则通过 `--image` 传递给 Codex CLI。

```typescript
const turn = await thread.run([
  { type: "text", text: "Describe these screenshots" },
  { type: "local_image", path: "./ui.png" },
  { type: "local_image", path: "./diagram.jpg" },
]);
```

### 恢复现有线程

会话线程（thread）持久化在 `~/.codex/sessions` 中。如果内存中的 `Thread` 对象丢失，可用 `resumeThread()` 重新构造它并继续。

```typescript
const savedThreadId = process.env.CODEX_THREAD_ID!;
const thread = codex.resumeThread(savedThreadId);
await thread.run("Implement the fix");
```

### 工作目录控制

Codex 默认在当前工作目录中运行。为避免不可恢复的错误，Codex 要求工作目录是 Git 仓库。你可以在创建线程时传入 `skipGitRepoCheck` 选项来跳过 Git 仓库检查。

```typescript
const thread = codex.startThread({
  workingDirectory: "/path/to/project",
  skipGitRepoCheck: true,
});
```

### 控制 Codex CLI 的环境

默认情况下，Codex CLI 会继承 Node.js 进程的环境。实例化 `Codex` 客户端时提供可选的 `env` 参数，即可完全控制 CLI 接收哪些变量，这对 Electron 应用等沙箱化宿主很有用。

```typescript
const codex = new Codex({
  env: {
    PATH: "/usr/local/bin",
  },
});
```

SDK 仍会在你提供的环境之上注入其必需的变量（例如 `CODEX_API_KEY`）。如果你设置了 `baseUrl`，SDK 会将其作为 `--config openai_base_url=...` 覆盖项传递。

### 传递 `--config` 覆盖项

使用 `config` 选项提供额外的 Codex CLI 配置覆盖项。SDK 接受一个 JSON 对象，将其展平为点分路径，并把值序列化为 TOML 字面量，然后以重复的 `--config key=value` 标志传递。

```typescript
const codex = new Codex({
  config: {
    show_raw_agent_reasoning: true,
    sandbox_workspace_write: { network_access: true },
  },
});
```

对于无法用点分路径表示的配置键，请通过 `configOverrides` 传递原始 TOML 覆盖项。每个条目都会原样作为单独的 `--config` 参数转发，不会修改 `CODEX_HOME`：

```typescript
const codex = new Codex({
  config: { default_permissions: "audit" },
  configOverrides: ['permissions.audit.filesystem={":root"="read","/path/to/project/.env"="deny"}'],
});
```

原始覆盖项在结构化的 `config` 覆盖项之后应用，并优先于后者。由 SDK 管理的设置（例如 `baseUrl`）以及线程专属选项会在此之后应用，并具有更高优先级。

## 开发 SDK

在 `sdk/typescript` 下运行 `pnpm typecheck`，可在不构建 SDK 的情况下检查源码、测试和示例。它使用 `tsrs`，即 TypeScript 7.1 的 Rust 移植版。`pnpm build` 使用 Microsoft 的原生 TypeScript 7.1 编译器来检查并输出打包后的声明文件。`pnpm lint` 运行 Oxlint。要运行示例，请先构建 SDK，并使用仓库指定的 Node.js 24 运行时。

`pnpm test` 会在启动 Jest 之前统一检查一次类型，这样每个 worker 只需转译自己加载的文件。如需持续进行类型检查，请在运行 `pnpm test:watch` 的同时运行 `pnpm typecheck --watch`。
