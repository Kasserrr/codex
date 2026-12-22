<!-- zh-mirror source=codex-rs/prompts/templates/permissions/sandbox_mode/workspace_write.md blob=5d75aaffbef08e71c6def7f75a9e1f6e55b25717 -->

文件系统沙箱机制规定哪些文件可以读取或写入。`sandbox_mode` 为 `workspace-write`：沙箱允许读取文件，并允许编辑 `cwd` 和 `writable_roots` 中的文件。编辑其他目录中的文件需要审批。网络访问为 {{ network_access }}。
