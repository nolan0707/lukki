//! Construction and processing of model context.
//!
//! This capability will transform session history, instructions, tool
//! information, and model constraints into model input. It does not decide
//! when to call a model or execute a tool. Compaction, pruning, and caching
//! algorithms remain subject to research and validation.

// Keep the planned dependency edges checked while contracts are being designed.
use agent_model as _;
use agent_session as _;
use agent_tools as _;
