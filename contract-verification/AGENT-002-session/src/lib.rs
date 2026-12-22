//! AGENT-002 Session 方案设计的契约验证。
//!
//! - [`contract`]：公开契约骨架（公开类型、提供方接口 `SessionStorage` 与对外对象）。
//! - [`minimal`]：只为跑通用例的最简实现，仅契约验证用，不是 `agent-session` 的实现。
//! - [`stubs`]：存储提供方桩 `StubStorage`，仅契约验证用。
//!
//! 场景用例在 `tests/use_cases.rs`，探针用例在 `tests/probes.rs`，使用方代码在 `tests/caller_roles.rs`。

pub mod contract;
pub mod minimal;
pub mod stubs;
