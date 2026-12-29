//! Reading a tool call into the one command.
//!
//! Pattern: Interpreter - the tool name is read against the listed words, the arguments walked once, every refusal named.

use std::collections::HashSet;

use fs_core_command::{Command, Mode, Param, ParamList, ParamName};

use crate::arguments::{Argument, Members};
use crate::error::{McpError, Problem};
use crate::tools::Tools;

/// The longest arguments text read, in bytes (the largest legal command is 64 KiB).
pub const ARGUMENTS_MAX: usize = 64 * 1024;

/// The command of a tool call: `tool` names one of the listed `tools`, `arguments` is ONE JSON object (an empty text is no
/// object and is refused; a call without arguments sends `{}`). The call is an act.
///
/// # Errors
/// An [`McpError`]: arguments over [`ARGUMENTS_MAX`], not one JSON object, an unknown tool, a member name that is no
/// parameter name or is given twice, a member that is neither a text nor a list of texts, an empty list item, or a bound of the
/// command.
pub fn read_tool_call(tool: &str, arguments: &str, tools: &Tools) -> Result<Command, McpError> {
    if arguments.len() > ARGUMENTS_MAX {
        return Err(McpError::new(Problem::ArgumentsTooLong));
    }
    let target = tools
        .spelled(tool)
        .ok_or_else(|| McpError::new(Problem::ToolUnknown))?;
    let Members(members) =
        serde_json::from_str(arguments).map_err(|_| McpError::new(Problem::NotOneObject))?;
    let mut seen = HashSet::new();
    let mut params = Vec::with_capacity(members.len());
    for (name_text, argument) in members {
        let name = ParamName::parse(&name_text)
            .map_err(|_| McpError::in_param(Problem::ParamName, &name_text))?;
        if !seen.insert(name.clone()) {
            return Err(McpError::in_param(Problem::DuplicateParam, &name_text));
        }
        let param = match argument {
            Argument::Text(text) => Param::Text(text),
            Argument::List(items) => {
                let items = items
                    .into_iter()
                    .collect::<Option<Vec<String>>>()
                    .ok_or_else(|| McpError::in_param(Problem::ListItemNotText, &name_text))?;
                ParamList::new(items)
                    .map(Param::List)
                    .map_err(|error| McpError::command(error, &name_text))?
            }
            Argument::Object(_) | Argument::Other => {
                return Err(McpError::in_param(Problem::NotTextOrList, &name_text));
            }
        };
        params.push((name, param));
    }
    Command::new(Mode::Act, target, params).map_err(|error| McpError::command(error, ""))
}
