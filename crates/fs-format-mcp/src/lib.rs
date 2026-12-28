//! The MCP tool call: a tool name and a JSON object of arguments give the one `Command`.
//!
//! Pattern: Adapter (a tool name and JSON members to the one `Command`); the list rule is the one of `fs-format-target`
//! (a list is an ordered list of non-empty texts, `[]` is the empty list), so every notation gives the same bytes.

mod arguments;
mod error;
mod read;
mod schema;
mod start;
mod tools;

pub use error::{McpError, Problem};
pub use read::{ARGUMENTS_MAX, read_tool_call};
pub use schema::{SchemaInput, SchemaTarget, workflow_start_schema};
pub use start::read_workflow_start;
pub use tools::{Tools, ToolsError};

/// The name of this format in a refusal (`mcp-syntax`).
pub const FORMAT_NAME: &str = "mcp";
