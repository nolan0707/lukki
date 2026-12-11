---
name: research-workflow
description: 创建、继续、审查或确认技术专题研究时使用。通过 research-workflow CLI 读取受控状态、执行已确认的阶段操作并解释诊断。
---

# 研究工作流

用户通过自然语言操作专题。本 Skill 负责理解意图和引导流程；`WORKFLOW.md` 与已确认的工具设计规定规则，`research-workflow` 负责检查和迁移。不要自行改写状态或降低检查要求。

## 开始或继续专题

先在仓库根目录运行：

```bash
./target/debug/research-workflow status --topic <TOPIC>
```

以返回的 JSON 为准，向用户展示阶段、`revision`、计划哈希和调研对象哈希。请求确认前重新读取状态，确保用户看到的是本次待确认对象。

如果返回 `STATE_NOT_FOUND`，可以先按 `docs/WORKFLOW.md` 起草 `00-research-plan.md`，再运行 `init`。`init` 只建立 `待确认` 状态，不代表用户已确认计划。已有历史专题不能未经用户同意直接纳入控制。

## 阶段操作

- 用户明确确认当前计划后，使用新的 `event_id` 调用 `confirm-plan`，传入当前 `revision` 和计划哈希。
- `调研中` 的计划修订会使旧确认失效；重新展示哈希并取得确认。
- 来源覆盖、综合和规则检查完成后，用当前 `revision` 调用 `submit-review`。
- 在 `调研审查` 中，只有用户明确确认当前调研并同意进入设计时，才调用 `confirm-research`，传入当前 `revision` 和调研对象哈希。
- 补证退回使用 `return-for-evidence`，完整提供原因、一个或多个 `--source` 和范围影响。
- 暂停和恢复分别使用 `pause`、`resume`。第一阶段不要尝试方案阶段的暂停恢复或后续生命周期命令。

每次迁移使用新的、可辨识的 `event_id`；只有工具指示重复同一请求时才复用。不要从旧答复复制已过期的版本或哈希。讨论、提问和摘要都不等于用户确认。

## 研究材料

受控文件由 Hook 按阶段保护。直接读取 `external/` 不能关联专题时，改用带 `RESEARCH_TOPIC=<TOPIC>` 的明确只读 Bash 命令。启动研究或设计子代理时，在 prompt 首行写 `Research-Topic: <TOPIC>`。`调研中` 启动研究子代理须确保计划确认仍有效；`方案中` 可以启动设计子代理，但不得借此补充新取证。

不要用 Write、Edit、Obsidian 或 shell 直接修改 `control/state.json`、`control/STATUS.md` 和记录文件。`host-hook` 只由项目 Hook 配置调用，不作为普通命令执行。

## 检查与结果

需要时运行 `check`；记录或投影异常时运行 `verify`，仅在权威状态有效但投影过期时用 `project` 修复。PostToolUse 返回的局部诊断不能代替迁移前的完整检查。

按 CLI 的权威结果报告成功、拒绝或检查失败，不预告阶段已经变化。退出码 0 表示通过或接受，1 表示规则违规或拒绝，2 表示检查失败。投影过期时说明权威迁移没有回滚，再处理投影。

本 Skill 不使用动态 shell 注入、`allowed-tools` 预授权或局部 Hook，也不调用模型进行规则检查。
