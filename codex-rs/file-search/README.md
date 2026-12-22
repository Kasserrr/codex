# codex_file_search

用于 Codex 的快速模糊文件搜索工具。

底层使用 <https://crates.io/crates/ignore>（`ripgrep` 使用的也是它）遍历目录（同时遵循 `.gitignore` 等规则），生成要搜索的文件列表，然后使用 <https://crates.io/crates/nucleo-matcher> 将用户提供的 `PATTERN` 与该语料进行模糊匹配。
