//! AGENT-003 Tools 方案设计的契约验证。
//!
//! - [`contract`]：`design.md` 第 6 节的公开契约骨架。
//! - [`minimal`]：只为跑通用例的最简实现，不是 `agent-tools` 的实现。
//! - [`stubs`]：端口的桩和手工轮询工具。
//!
//! 场景用例在 `tests/use_cases_*.rs`，探针用例在 `tests/probes.rs`，只经公开类型和端口 trait 操作。

pub mod contract;
pub mod minimal;
pub mod stubs;
