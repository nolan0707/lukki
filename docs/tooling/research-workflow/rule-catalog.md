# 规则目录（规范 v3）

工具只实现可判定、机械的约束；语义判断由 `docs/WORKFLOW.md` 的验收 rubric 与独立审查者负责。

## 阻断规则

| 代码 | 检查 | 触发条件 |
| --- | --- | --- |
| `ARTIFACT_NOT_FROZEN` | 交接前当前阶段产物已冻结 | 前进或确认时对应产物未冻结 |
| `ARTIFACT_MISSING` | 冻结产物存在 | 冻结记录指向的文件不存在 |
| `FROZEN_ARTIFACT_MODIFIED` | 冻结后摘要一致 | 文件在冻结后被修改 |
| `ARTIFACT_STALE` | 待复核产物重新冻结 | 回溯后未复核就交接或确认 |
| `ARTIFACT_PATH_INVALID` | 冻结当前阶段产物 | 路径不是当前阶段对应文件 |
| `ARTIFACT_NOT_FOUND` | 冻结文件存在 | 冻结时文件不存在 |
| `CONFIRMATION_REQUIRED` | 离开确认关卡前有有效确认 | 方向、需求基线、设计或交付确认缺失或失效 |
| `REVIEW_BLOCKING_UNRESOLVED` | 审查阻断项闭环 | 已解决数小于阻断项数时 `advance` 或 `confirm` |
| `REVIEW_COUNT_INVALID` | 解决数不超过阻断项数 | `record-review` 数量非法 |
| `REQUIREMENT_NAME_MISSING` | 需求有名称 | 需求小节标题在 `F`/`N` 编号后没有名称 |
| `REQUIREMENT_FIELD_MISSING` | 需求字段完整 | 需求缺适用对象、触发条件、可观察结果、前提、边界或依据 |
| `REQUIREMENT_SCENARIO_MISSING` | 需求有判定场景 | 需求小节里没有 `F`/`N` 编号加 `-S` 和序号的场景 |
| `REQUIREMENT_MIXES_DESIGN` | 需求独立于设计 | 需求正文引用 `design.md` 或 `C` 编号 |
| `CONSTRAINT_FIELD_MISSING` | 设计约束依据与限定完整 | 约束缺主要依据或限定 |
| `QUESTION_FIELD_MISSING` | 正式问题四要素完整 | 问题缺服务的决策、改变决策的答案、失效条件或证据依据 |
| `TRANSITION_INVALID` | 按顺序前进 | 跳过阶段或阶段不可前进 |
| `RETURN_TARGET_INVALID` | 回溯到当前阶段或上游阶段 | 目标在当前阶段下游；或目标是当前阶段但本阶段没有已冻结产物 |
| `RETURN_REASON_REQUIRED` | 回溯写明原因 | 原因为空 |
| `CONFIRMATION_SUMMARY_REQUIRED` | 确认写明决策摘要 | 摘要为空 |
| `REVISION_MISMATCH` | 使用当前状态版本 | `expected_revision` 与当前版本不一致 |
| `TOPIC_ID_INVALID` | 专题标识合法 | 含小写字母或非法字符 |
| `TOPIC_EXISTS` | 不重复初始化 | 状态已存在 |
| `PHASE_NOT_PAUSABLE` / `PHASE_NOT_PAUSED` | 暂停恢复状态正确 | 非法暂停或恢复 |
| `PHASE_NOT_ABANDONABLE` | 终态不能放弃 | 已稳定或不采用后放弃 |
| `PROJECTION_STALE` | 投影与权威状态一致 | `STATUS.md` 与状态不一致 |
| `STATE_NOT_FOUND` | 状态存在且可解析 | 状态缺失、规范版本不符或解析失败；规范版本不符时用 `migrate` |
| `WORKFLOW_VERSION_NOT_OLDER` | 只迁移旧版本状态 | `migrate` 时状态已是当前规范版本 |
| `STATE_WRITE_FAILED` | 状态与投影可写 | 磁盘或权限失败 |

## 内容检查把守的命令

产物内容类规则（`ARTIFACT_*`、`FROZEN_ARTIFACT_MODIFIED`、`REQUIREMENT_*`、`CONSTRAINT_*`、`QUESTION_*`）只阻断交接类命令 `freeze`、`advance`、`confirm`。记录类命令 `return`、`record-review`、`checkpoint`、`pause`、`resume`、`abandon`、`migrate` 不声明产物合格，产物有阻断问题时仍然接受，否则无法回溯修正；它们只受自身参数规则与 `REVISION_MISMATCH` 约束。

## 提示规则

| 代码 | 检查 | 说明 |
| --- | --- | --- |
| `ARTIFACT_STALE`（检查输出） | 待复核产物 | 提示复核后重新冻结，不阻止查看 |
| `CURRENT_ARTIFACT_MISSING` | 当前阶段产物已创建 | 提示按内容契约创建 |
| `REVIEW_BLOCKING_UNRESOLVED`（检查输出） | 审查阻断项未闭环 | 提示在离开证伪审查前解决 |

## 不纳入工具的检查

结论是否有证据支持、证据与结论是否矛盾、需求是否真正方案无关、问题前提是否成立、范围是否虚报、综合与取舍质量、审查是否充分。这些由验收 rubric 与独立审查者判断，工具不声称自动通过。

## 流程体检

统计各规则的触发次数、属实比例与触发后的改写量；长期低收益或只造成格式摩擦的规则应调整或移除，修订规范与测试后同步更新本目录。
