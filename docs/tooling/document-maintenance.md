# 项目文档维护

仓库根目录同时是 Obsidian Vault。项目 Markdown 的创建、读取、检索、追加、重命名、移动和链接维护统一遵循 `obsidian:obsidian-cli` 技能流程，保留兼容 GitHub 的相对 Markdown 链接，不为了纳入 Vault 而复制文件、搬目录或批量改成 WikiLink。新建或重写中文文档的最终稿使用 `humanizer-zh` 处理。

1. 开始文档工作前运行 `obsidian help`，确认桌面端和 CLI 可用。
2. 从仓库根目录运行 `obsidian vault info=path`，确认输出为当前仓库根目录。存在多个 Vault 时，写操作必须再次核对目标。
3. 使用精确的 Vault 相对 `path=` 定位项目文档，避免同名文件歧义。
4. 常规短文档使用 `create`、`append` 等 CLI 命令。命令即使失败也可能退出 0，必须检查实际输出，并再次读取文件确认结果。
5. `content=` 中 `\n` 和 `\t` 会被转换且没有转义机制。含反斜杠或约 4 KB 以上的正文按技能规定直接写入目标笔记文件，再用 CLI 读取、搜索和维护链接。
6. 重命名和移动使用 `rename`、`move`，不用文件系统 `mv` 或 `eval` 代替。删除不使用 `permanent`，除非用户明确要求。
7. 中文最终稿按 `humanizer-zh` 技能审阅；技能安装在 `~/.claude/skills/humanizer-zh`。当前进程无法通过 Skill 工具加载时，先读取该目录下的 `SKILL.md` 并遵循其中规则，同时向用户说明限制。润色保留事实、限定条件、代码、命令、路径、链接目标和完成状态，不改变技术结论。
8. Obsidian 桌面端未运行或 CLI 无响应时，改用文件工具写入并读取核对，向用户说明这一限制。
