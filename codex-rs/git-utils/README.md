# codex-git-utils

用于与 git 交互的辅助工具，包括应用补丁。该 crate 还提供了一组轻量的基线 API，面向仅把 git 当作可重置 diff 机制的内部目录：`ensure_git_baseline_repository` 会保留可用的 `root/.git` 基线，在基线缺失或不可用时则新建一个；`reset_git_repository` 会用一个全新的单提交基线替换 `root/.git`；`diff_since_latest_init` 返回从该基线到当前目录内容的结构化文件变更以及统一格式（unified）diff。

```rust,no_run
use std::path::Path;

use codex_git_utils::{apply_git_patch, ApplyGitRequest};

let repo = Path::new("/path/to/repo");

// Apply a patch (omitted here) to the repository.
let request = ApplyGitRequest {
    cwd: repo.to_path_buf(),
    diff: String::from("...diff contents..."),
    revert: false,
    preflight: false,
};
let result = apply_git_patch(&request)?;
```
