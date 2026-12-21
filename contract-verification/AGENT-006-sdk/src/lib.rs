//! AGENT-006 SDK 方案设计的契约验证。
//!
//! - [`contract`]：公开契约骨架（公开类型、提供方接口 `Engine` 与 `ConversationChannel`、访问器）。
//! - [`minimal`]：只为跑通用例的最简实现，仅契约验证用，不是具体能力 Crate 的实现。
//! - [`stubs`]：运行组件的脚本化桩（`StubEngine`），仅契约验证用，不随目标 Crate 分发。
//!
//! 场景用例在 `tests/use_cases_*.rs`，探针用例在 `tests/probes.rs`，使用方代码在 `tests/caller_e2e.rs` 与 `tests/caller_roles.rs`。

pub mod contract;
pub mod minimal;
pub mod stubs;
