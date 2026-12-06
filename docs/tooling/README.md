# 工程工具规划

`tooling/` 保存辅助项目工程与协作流程的工具规划、设计与使用文档，例如研究文档检查和自动化质量记录。这里不属于 `docs/topics/` 的技术研究专题；实际交付状态见 [`CURRENT_STATUS.md`](../CURRENT_STATUS.md)。

每个工具使用独立子目录，说明要解决的问题、核心规则、运行边界、完整设计方案、开发流程和验证方式。实际编码前仍需用户确认设计方案和分阶段交付范围，不为未来设想预先创建空 Crate。

规划文档与实现目录固定分离：

- `docs/tooling/<tool-name>/`：工程工具的规划、设计和使用文档。
- `tools/<tool-name>/`：经确认后的工程工具实现，是仓库顶层独立工具链目录。
- `crates/agent-tools/`：Agent 运行时调用工具的契约与执行能力，不存放研究工作流或工程检查工具。

工程工具不得放入 `agent-tools` 或其他 Agent 能力 Crate，也不得与这些能力 Crate 互相依赖。

当前入口：

- [`research-workflow/`](research-workflow/README.md)：研究阶段控制、自动检查规则和分阶段交付的完整迁移链；完整方案和第一阶段范围已确认，构建与使用入口见工具说明。
