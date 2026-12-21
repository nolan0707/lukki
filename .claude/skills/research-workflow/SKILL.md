# 研究工作流操作入口

本 Skill 说明如何操作 `research-workflow` 工具与独立审查者。核心规范、阶段与交接契约、确认语义、审查与回溯规则以 `docs/WORKFLOW.md` 为唯一权威；阶段细则按需从 `docs/workflow/` 加载，验收 rubric 在 `docs/rubrics/`。本 Skill 不重述规范。

## 读取状态

在仓库根目录运行：

```bash
./target/debug/research-workflow status --topic <TOPIC>
```

以返回 JSON 的 `state` 与 `diagnostics` 为准，向用户展示阶段、`revision`、有效确认与冻结产物。`diagnostics` 中 `severity` 为 `blocking` 的项会阻断迁移，`advisory` 只提示。

状态不存在时先按 `docs/topics/_template/` 创建专题目录与 `direction.md`，再运行 `init --topic <TOPIC>`。

## 阶段操作

所有变更命令都带 `--event-id` 与 `--expected-revision`；`event-id` 重复时幂等返回，`expected-revision` 过期时返回 `REVISION_MISMATCH`，重新读取状态后再试。

- `freeze --path docs/topics/<TOPIC>/<当前阶段产物>`：记录当前阶段产物摘要并冻结。产物被修改后 `check` 报 `FROZEN_ARTIFACT_MODIFIED`。
- `confirm --decision direction|requirements|design|delivery --summary "<确认的决策或风险>"`：记录用户确认。只有用户明确确认后才调用；不得由 Claude 代替用户确认。
- `advance --to <下一阶段>`：按 `WORKFLOW.md` 顺序前进，自动检查冻结产物、确认关卡、审查阻断项闭环与产物字段。
- `return --to <上游阶段或当前阶段> --reason "<原因>" --impact <编号>`：阶段回溯；目标阶段及其下游的产物标记待复核，受影响确认重开。用户在确认关卡要求调整本阶段已冻结产物时，回溯到当前阶段解冻，修改后重新 `freeze`。
- `record-review --blocking <n> --resolved <m>`：登记独立审查者的阻断项与已解决数量。
- `checkpoint --summary "<小结>" --next-step "<下一步>" --pending <项>`：记录检查点，用于长阶段与中断恢复。
- `pause --reason "<原因>"` / `resume`：暂停与恢复。
- `abandon --reason "<原因>"`：标记不采用。
- `migrate`：状态里的规范版本落后于当前版本时，把它更新到当前版本并留下记录。只改版本，不替专题补内容；`status` 提示规范版本不符时使用。
- `check`、`verify`、`project`：检查、核对投影、重建投影。投影过期时先确认权威状态有效再 `project`。

## 独立审查者

综合、需求基线、方案设计的独立审查和方案设计中的契约评审交给专职的 `independent-reviewer` 子代理（用户亲自审查时除外），只提供冻结产物与 `docs/rubrics/` 中对应的 rubric（按 `docs/rubrics/README.md` 选择：设计审查加载 `design-process.md` 与 `design-contract.md`，契约评审只加载 `design-contract.md`），不提供作者推理过程。图的绘制与修订交给 `excalidraw-diagrammer` 子代理，研究者不手工改图源或导出图。按需使用 `evidence-coverage-checker` 与 `design-contrast`（后者先独立写使用方代码并推导候选，再对照来源）。子代理 prompt 首行写 `Research-Topic: <TOPIC>`。阻断项须逐条回应并更新 `record-review` 后才能继续；阻断项未全部闭环时 `advance` 与 `confirm` 都会拒绝。产物引用了用例结果或变异检查结果时，审查者按产物登记的命令重新运行并比对。

## 恢复

中断后先 `status`，再读最新检查点与冻结产物摘要；确认状态与磁盘一致后从未完成的下一步继续。已确认且输入未变的工作不重做。

## 结果报告

按工具 JSON 报告成功、拒绝或检查失败；退出码 0 表示接受或通过，1 表示拒绝，2 表示检查失败。工具检查只覆盖可判定约束，语义质量仍由 rubric 与独立审查者判断。
