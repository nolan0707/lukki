# 工具开发流程

1. 先对照 `docs/WORKFLOW.md` 确认要实现的规则或命令是否属于工具职责（可判定、机械、结构或权限）；语义判断不进入工具。
2. 在 `tools/research-workflow/tests/` 先写失败测试，覆盖正例、反例与边界（重复事件、版本冲突、回溯、待复核产物、投影过期）。
3. 实现规则或命令，保持错误信息可操作，阻断与提示分级清楚。
4. 运行 `cargo fmt --all -- --check`、`cargo check --workspace --all-targets --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`。
5. 更新 `docs/tooling/research-workflow/` 对应文档；规范变化时先改 `docs/WORKFLOW.md` 并递增规范版本。
6. 不提交或推送 Git，除非用户明确要求。
