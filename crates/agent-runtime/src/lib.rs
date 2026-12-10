//! Frontend-neutral application facade for agent runs.
//!
//! `AgentRuntime` will be introduced here after its command, event, approval, and
//! cancellation semantics have been designed. This crate contains no CLI,
//! HTTP, terminal, or platform-specific interaction.

// Keep the planned dependency edge checked while contracts are being designed.
use agent_loop as _;
