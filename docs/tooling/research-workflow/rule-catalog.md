# 规则目录（规范 v5）

工具只实现可判定、机械的约束；语义判断由 `docs/rubrics/` 的验收 rubric 与独立审查者负责。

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
| `REQUIREMENT_SCENARIO_CROSS_REF` | 判定场景只判定本需求 | 需求小节里出现其他需求的场景编号（形如 `F02-S1`） |
| `REQUIREMENT_ROLE_TABLE_MISMATCH` | 角色表与适用对象一致 | 角色表“适用的需求”列与需求的“适用对象”字段不一致，或适用对象写了角色表没有的角色 |
| `REQUIREMENT_TRACE_MISMATCH` | 问题—需求追踪双向一致 | 追踪表与需求的“依据”或设计约束的“关联问题”不一致 |
| `CONSTRAINT_FIELD_MISSING` | 设计约束依据与限定完整 | 约束缺主要依据或限定 |
| `QUESTION_FIELD_MISSING` | 正式问题四要素完整 | 问题缺服务的决策、改变决策的答案、失效条件或证据依据 |
| `DESIGN_SECTION_MISSING` | 设计包含内容契约要求的全部小节 | 方案设计产物缺目标与非目标、使用方代码、设计问题、决策记录、领域模型、契约走查、总体图、契约验证、需求覆盖、约束遵守、外部依赖、未解决限制或后续待办 |
| `DESIGN_QUESTION_MISSING` | 至少有一个设计问题 | 设计中没有“### DQ”加序号的小节 |
| `DESIGN_QUESTION_FIELD_MISSING` | 设计问题字段完整 | 设计问题缺候选、来源对照、候选比较、选择、拒绝理由、后果与风险或推翻条件 |
| `DESIGN_CANDIDATES_TOO_FEW` | 每个设计问题至少两个候选 | 候选下少于两项，且没有“唯一候选理由”字段 |
| `DESIGN_OBJECT_FIELD_MISSING` | 领域模型逐个对象写明五项 | 领域模型没有含存在理由、必要性、身份与生命周期、关系、命名依据列的表格 |
| `DESIGN_WALKTHROUGH_INCOMPLETE` | 契约走查齐全 | 契约走查缺对外操作、返回值、公开类型、调用方义务或契约质量自检 |
| `DESIGN_QUALITY_SELFCHECK_MISSING` | 契约质量逐项自检 | 自检表缺 R8、R9、R15—R23 中任一项 |
| `DESIGN_REQUIREMENT_UNCOVERED` | 需求覆盖齐全 | 需求覆盖一节没有出现需求基线的某个 F、N 或 C 编号 |
| `DESIGN_DIAGRAM_MISSING` | 两张总体图嵌入正文且文件存在 | 总体图一节嵌入的图少于两张，或嵌入的图文件不存在。`check` 中为提示（契约评审通过前不阻断），冻结、前进或确认设计时为阻断 |
| `DESIGN_EVIDENCE_UNKNOWN` | 设计引用的证据编号存在于取证索引 | 设计正文出现证据索引（`evidence.md` 中的 `E` 编号表）没有的编号；索引没有编号表时不检查 |
| `DESIGN_EVIDENCE_SOURCE_MISMATCH` | 证据编号归属与句中来源一致 | 按分号、句号、换行切分的句子里只提到一个来源时，引用了属于其他来源的编号（如句中说 Claude Code 却引用 Codex 的条目）；同句比较多个来源时不判定 |
| `DESIGN_VERIFICATION_RECORD_INCOMPLETE` | 契约验证记录齐全 | 契约验证一节缺场景用例、探针用例、变异检查或契约评审 |
| `DESIGN_VERIFICATION_DIR_MISSING` | 契约验证目录存在 | 设计中写出的 `contract-verification/<目录>/` 不存在 |
| `DESIGN_SCENARIO_WITHOUT_CASE` | 每个判定场景有用例 | 需求基线的某个判定场景编号在契约验证目录的代码里没有出现 |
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

产物内容类规则（`ARTIFACT_*`、`FROZEN_ARTIFACT_MODIFIED`、`REQUIREMENT_*`、`CONSTRAINT_*`、`QUESTION_*`、`DESIGN_*`）只阻断交接类命令 `freeze`、`advance`、`confirm`。记录类命令 `return`、`record-review`、`checkpoint`、`pause`、`resume`、`abandon`、`migrate` 不声明产物合格，产物有阻断问题时仍然接受，否则无法回溯修正；它们只受自身参数规则与 `REVISION_MISMATCH` 约束。

## 提示规则

| 代码 | 检查 | 说明 |
| --- | --- | --- |
| `ARTIFACT_STALE`（检查输出） | 待复核产物 | 提示复核后重新冻结，不阻止查看 |
| `CURRENT_ARTIFACT_MISSING` | 当前阶段产物已创建 | 提示按内容契约创建 |
| `REVIEW_BLOCKING_UNRESOLVED`（检查输出） | 审查阻断项未闭环 | 提示在离开证伪审查前解决 |

## 不纳入工具的检查

设计好不好用、名称是否说调用方的事、选择的后果是否写清、接口划分是否合理、契约是否一致、图和正文是否相符、结论是否有证据支持、证据与结论是否矛盾、需求是否真正方案无关、问题前提是否成立、范围是否虚报、综合与取舍质量、审查是否充分。这些由 `docs/rubrics/` 的验收 rubric 与独立审查者判断，工具不声称自动通过。

## 流程体检

统计各规则的触发次数、属实比例与触发后的改写量；长期低收益或只造成格式摩擦的规则应调整或移除，修订规范与测试后同步更新本目录。
