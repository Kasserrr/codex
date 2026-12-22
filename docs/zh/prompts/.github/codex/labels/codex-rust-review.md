<!-- zh-mirror source=.github/codex/labels/codex-rust-review.md blob=ae74953a5c11c6d9b6c21da77329d1f39ef803b6 -->

审查此 PR，并以一条非常简洁的最终消息作答，使用 Markdown 格式。

其中应当包含对改动的总结（1-2 句话），必要时附上几个要点。

然后给出**审查意见**（1-2 句话加若干要点，语气友好）。

审查时需要留意的事项：

## 总体原则

- **确保 pull request 正文解释了改动背后的动机。** 如果作者没有做到这一点，请指出来；如果你认为自己能够推断出改动的动机，请拟一段文案供其采用。
- 理想情况下，PR 正文还应包含对改动的简短总结。对于小改动，PR 标题可能就足够了。
- 每个 PR 最好只做一件概念上独立的事。例如，如果一个 PR 既做了重构又引入了新功能，请提出异议，并建议把重构放到单独的 PR 中。这会让审查者更轻松，因为重构改动往往波及面很广，但审查起来很快。
- 引入新代码时，要留意与现有代码重复的代码。一旦发现，请提出重构现有代码的方式，使其得到复用。

## 代码组织

- `codex-rs` 中 Cargo workspace 里的每个 crate 都有特定用途：如果你认为新代码没有放在正确的 crate 中，请注明。
- 尽可能让 `core` crate 保持精简。非核心但可共享的逻辑通常很适合放进 `codex-rs/common`。
- 警惕大文件，并就如何把内容拆分成大小更合理的文件提出建议。
- Rust 文件的组织方式通常应当是：API 的公开部分靠近文件顶部，辅助函数放在下面。这类似于新闻写作中推崇的“倒金字塔”结构。

## 测试中的断言

断言整个对象相等，而不是做“零碎比较”，即对各个字段分别执行 `assert_eq!()`。

请注意，单元测试还起到“可执行文档”的作用。如下例所示，“零碎比较”往往更冗长、覆盖更少，作为可执行文档也不那么有用。

例如，假设你有如下枚举：

```rust
#[derive(Debug, PartialEq)]
enum Message {
    Request {
        id: String,
        method: String,
        params: Option<serde_json::Value>,
    },
    Notification {
        method: String,
        params: Option<serde_json::Value>,
    },
}
```

这是一个*零碎*比较的示例：

```rust
// BAD: Piecemeal Comparison

#[test]
fn test_get_latest_messages() {
    let messages = get_latest_messages();
    assert_eq!(messages.len(), 2);

    let m0 = &messages[0];
    match m0 {
        Message::Request { id, method, params } => {
            assert_eq!(id, "123");
            assert_eq!(method, "subscribe");
            assert_eq!(
                *params,
                Some(json!({
                    "conversation_id": "x42z86"
                }))
            )
        }
        Message::Notification { .. } => {
            panic!("expected Request");
        }
    }

    let m1 = &messages[1];
    match m1 {
        Message::Request { .. } => {
            panic!("expected Notification");
        }
        Message::Notification { method, params } => {
            assert_eq!(method, "log");
            assert_eq!(
                *params,
                Some(json!({
                    "level": "info",
                    "message": "subscribed"
                }))
            )
        }
    }
}
```

这是一个*深度*比较：

```rust
// GOOD: Verify the entire structure with a single assert_eq!().

use pretty_assertions::assert_eq;

#[test]
fn test_get_latest_messages() {
    let messages = get_latest_messages();

    assert_eq!(
        vec![
            Message::Request {
                id: "123".to_string(),
                method: "subscribe".to_string(),
                params: Some(json!({
                    "conversation_id": "x42z86"
                })),
            },
            Message::Notification {
                method: "log".to_string(),
                params: Some(json!({
                    "level": "info",
                    "message": "subscribed"
                })),
            },
        ],
        messages,
    );
}
```

## 更多需要留意的 Rust 具体细节

- 不要使用 `unsafe`（除非你有非常非常充分的理由，比如直接使用某个操作系统 API 且不存在安全的封装）。例如，有些情况下为了使用 `std::env::set_var()` 会很想用 `unsafe`，但这确实是 `unsafe` 的，并且已多次导致竞态条件。（遇到这种情况时，请寻找环境变量以外的机制来做配置。）
- 如果小型枚举或 newtype 模式有助于提升 Rust 代码的可读性，且不会显著增加认知负担或代码行数，请鼓励使用。
- 如果你发现 diff 中的改动有机会采用更地道的 Rust 写法，请给出具体建议。例如，倾向于使用表达式而不是 `return`。
- 修改 `Cargo.toml` 文件时，确保依赖列表保持按字母顺序排列。还要考虑新依赖是否添加到了合适的位置（例如 `[dependencies]` 与 `[dev-dependencies]`）

## Pull Request 正文

- 如果改动的性质似乎包含视觉方面的内容（对 `codex-rs/tui` 的改动往往如此），请在合适的情况下建议附上截图或视频来演示改动。
- 鼓励在合适的地方引用现有的 GitHub issue 和 PR，不过你很可能没有网络访问权限，因此在这方面可能帮不上忙。

# PR 信息

{CODEX_ACTION_GITHUB_EVENT_PATH} 包含触发此 GitHub 工作流的 JSON。其中包含定义此 PR 的 `base` 和 `head` 引用。这两个引用在本地都可用。
