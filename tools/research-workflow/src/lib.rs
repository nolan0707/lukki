//! Deterministic controls for the repository research workflow.
//!
//! The library performs no process input, output, or termination. Those concerns
//! belong to the binary's CLI and Claude Code hook adapters.

pub mod cli;
pub mod host;
pub mod model;
pub mod projection;
pub mod rules;
pub mod snapshot;
pub mod store;
pub mod workflow;

pub use model::{CliOutput, Diagnostic, Phase};
pub use workflow::{Request, execute};
