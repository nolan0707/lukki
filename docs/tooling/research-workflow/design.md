# research-workflow 设计（规范 v5）

本文说明工具如何实现 `docs/WORKFLOW.md`，不构成另一份规范。规范与实现冲突时以 `docs/WORKFLOW.md` 为准并修复工具。

## 定位

工具负责可判定、机械、与结构或权限有关的工作：

- 阶段状态、检查点、暂停恢复与回溯记录；
- 决策确认记录（确认决策摘要，不绑定全文哈希）；
- 产物冻结、摘要核对与待复核标记；
- 一致性检查（编号、字段、依据链接、冻结产物、审查阻断项、投影）；
- 状态投影与 Hook 写入边界。

工具不判断结论是否有证据支持、需求是否真正方案无关、综合与取舍质量、审查是否充分；这些由 `docs/rubrics/` 的验收 rubric 与独立审查者负责。

## 状态模型

每个专题的权威状态保存在 `docs/topics/<TOPIC>/state/state.json`，`STATUS.md` 是工具生成的阅读投影。

`state.json` 字段：

- `schema_version`：2；`workflow_version`：5；`topic`。规范版本与当前不一致的状态只能用 `migrate` 读取和更新。
- `phase`：当前阶段；`revision`：状态版本，每次变更递增。
- `resume_phase`：暂停时保存的恢复阶段。
- `artifacts`：冻结产物列表，每项含阶段、路径、SHA-256、修订号与 `stale` 标记。
- `confirmations`：确认记录，含确认对象（方向、需求基线、设计、交付）、决策摘要、是否有效、重开原因。
- `checkpoints`：检查点，含阶段、小结、下一步、待核验项与时间。
- `review`：独立审查的阻断项总数与已解决数。
- `records`：事件历史，含 `event_id`、事件类型、阶段变化、原因、影响范围与版本。

写入使用临时文件加原子替换；变更命令要求 `--expected-revision`，重复的 `--event-id` 幂等返回。状态文件被手工修改不会自动修复，`check` 与 `verify` 会报告投影与状态不一致。

## 命令面

- `init --topic`：建立方向中状态。
- `status` / `check` / `verify` / `project`：读取、检查、核对与重建投影。
- `freeze --path`：冻结当前阶段产物并记录摘要。
- `advance --to`：按阶段顺序前进，检查冻结产物、确认关卡、审查阻断项与产物字段。
- `return --to --reason --impact`：回溯到上游阶段，或回到当前阶段以解冻本阶段已冻结产物；目标阶段及其下游的产物标记待复核，受影响确认重开。
- `confirm --decision --summary`：记录用户确认，要求对应阶段产物已冻结。
- `record-review --blocking --resolved`：登记审查阻断项与解决数量。
- `checkpoint --summary --next-step --pending`：记录检查点。
- `pause` / `resume` / `abandon`。
- `migrate`：把旧规范版本下建立的专题状态更新到当前规范版本并留下记录；只改版本，不替专题补内容。
- `host-hook`：由项目 Hook 调用，不直接执行。

## 检查规则

工具规则只覆盖可判定约束，阻断与提示的区分见 [`rule-catalog.md`](rule-catalog.md)。`check` 聚合规则输出 JSON 诊断（代码、级别、路径、消息、修复建议）；交接类命令（`freeze`、`advance`、`confirm`）提交前执行阻断检查，失败关闭；记录类命令（`return`、`record-review`、`checkpoint`、`pause`、`resume`、`abandon`、`migrate`）不受产物内容检查阻断。最近一次审查的阻断项未全部闭环时，`advance` 与 `confirm` 在任何阶段都拒绝。

## Hook 写入边界

PreToolUse Hook 拒绝：

- 直接写入专题 `state/` 目录；
- 修改已冻结且未标记待复核的产物；
- 在无有效设计确认时写入 `crates/` 或 `experiments/` 下的 Rust 源码与 `Cargo.toml`；
  方案设计阶段的契约验证代码放在 `contract-verification/<专题>/`，Hook 暂不检查该路径；
- 设计确认前创建验证或交付记录；
- 带 `Research-Topic:` 首行的子代理指向不存在或未初始化的专题。

写入保护不依赖规范版本：尚未迁移的专题仍按旧状态受保护。

## 测试

测试覆盖每条阻断规则的正反例、提示规则不阻断、完整流程到稳定、确认关卡、审查闭环、回溯后待复核与确认重开、暂停恢复、幂等与版本冲突、投影修复以及 Hook 写入边界。
