# oai-codex-ansi-escape

一组小型辅助函数，封装了 <https://crates.io/crates/ansi-to-tui> 的功能：

```rust
pub fn ansi_escape_line(s: &str) -> Line<'static>
pub fn ansi_escape<'a>(s: &'a str) -> Text<'a>
```

优点：

- `ansi_to_tui::IntoText` 不会进入整个 TUI crate 的作用域
- 如果 `IntoText` 返回 `Err`，我们会 `panic!()` 并记录日志，调用方无需自行处理
