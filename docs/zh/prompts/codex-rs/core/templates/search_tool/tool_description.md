<!-- zh-mirror source=codex-rs/core/templates/search_tool/tool_description.md blob=6472011c207abe5820ecdd5b10ff081d0268ca67 -->

# 应用（连接器）工具发现

使用 BM25 搜索应用/连接器的工具元数据，并在下一次模型调用中公开匹配的工具。

你可以访问以下应用/连接器的所有工具：
{{app_descriptions}}
其中某些工具可能没有预先提供给你，你应当使用此工具（`tool_search`）搜索所需的工具，并为上述应用加载它们。对于上述应用，始终使用 `tool_search` 而不是 `list_mcp_resources` 或 `list_mcp_resource_templates` 来发现工具。
