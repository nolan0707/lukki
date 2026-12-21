//! Deterministic controls for the repository research workflow (spec v4).
//!
//! The library manages stage state, checkpoints, decision confirmations,
//! artifact freezing, consistency checks, and projections. It performs no
//! process input, output, or termination; those belong to the binary CLI and
//! Claude Code hook adapters.

pub mod check;
pub mod cli;
pub mod design;
pub mod host;
pub mod model;
pub mod projection;
pub mod store;
pub mod workflow;

pub use model::{CliOutput, Diagnostic, Phase};
pub use workflow::{Request, execute};
