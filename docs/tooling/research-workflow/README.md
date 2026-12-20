# research-workflow

`tools/research-workflow` 是研究工作流的确定性工具，对应规范版本 3。它管理专题阶段状态、检查点、决策确认、产物冻结与摘要、一致性检查和状态投影；语义质量由 `docs/WORKFLOW.md` 的验收 rubric 与独立审查者判断，工具不声称自动通过。

## 文件

- [`design.md`](design.md)：状态模型、命令面、检查规则与端到端设计。
- [`state-machines.md`](state-machines.md)：阶段迁移、回溯、暂停与恢复。
- [`rule-catalog.md`](rule-catalog.md)：工具实现的阻断与提示规则。
- [`development-workflow.md`](development-workflow.md)：工具自身开发与验证流程。
- [`research-output-evaluation.md`](research-output-evaluation.md)：流程体检与 rubric 检查项评估。

## 使用

```bash
./target/debug/research-workflow status --topic <TOPIC>
./target/debug/research-workflow check --topic <TOPIC>
./target/debug/research-workflow verify --topic <TOPIC>
./target/debug/research-workflow project --topic <TOPIC>
```

命令接口与参数见 `--help`；操作流程见项目 Skill `.claude/skills/research-workflow/SKILL.md`。
