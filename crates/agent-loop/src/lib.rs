//! Agent loop contracts and orchestration.
//!
//! The loop will coordinate model calls, context construction, tool execution,
//! and session updates. Its state machine and stop conditions are not yet
//! implemented or presented as stable API.

// Keep the planned dependency edge checked while contracts are being designed.
use agent_context as _;
