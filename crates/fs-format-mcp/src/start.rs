//! The generic start of a workflow by an MCP call.
//!
//! Pattern: Interpreter - ONE tool starts any workflow with the act command: the target is `workflow` (a name) or `module` with
//! `word` (a word of a module, which the module resolves to its workflow); `subject` is an object id; `inputs` is ONE nested
//! object of text values, one level deep, so an input can never collide with `workflow`, `module`, `word` or `subject`. In the
//! command an input and the subject ride as the typed names of `fs-core-command` (`ParamName::input`, `ParamName::subject`):
//! this crate holds no spelling of its own. Which inputs a workflow declares, and which are missing, is the host's to say; this reads syntax only.

use std::collections::HashSet;

use fs_core_command::{Command, Mode, Param, ParamName, Target, WorkflowName};
use fs_core_value::{CheckedName, ModuleName, ObjectId};
use fs_format_synonyms::command_word;

use crate::arguments::{Argument, Members};
use crate::error::{McpError, Problem};
use crate::read::ARGUMENTS_MAX;

/// The act command that starts a workflow, read from the ONE JSON object of the start arguments.
///
/// # Errors
/// An [`McpError`]: arguments over [`ARGUMENTS_MAX`], not one JSON object, a key of the start that is unknown or given twice,
/// no target or two (`workflow` and `module`/`word`), a name or `subject` that is no text or no name, an input that is a list
/// (`InputList`) or no text, an input name that is no parameter name, or a bound of the command.
pub fn read_workflow_start(arguments: &str) -> Result<Command, McpError> {
    if arguments.len() > ARGUMENTS_MAX {
        return Err(McpError::new(Problem::ArgumentsTooLong));
    }
    let Members(members) =
        serde_json::from_str(arguments).map_err(|_| McpError::new(Problem::NotOneObject))?;
    let mut seen = HashSet::new();
    let (mut workflow, mut module, mut word, mut subject, mut inputs) =
        (None, None, None, None, None);
    for (key, value) in members {
        if !seen.insert(key.clone()) {
            return Err(McpError::in_param(Problem::DuplicateParam, &key));
        }
        match key.as_str() {
            "workflow" => workflow = Some(text(value, &key)?),
            "module" => module = Some(text(value, &key)?),
            "word" => word = Some(text(value, &key)?),
            "subject" => subject = Some(text(value, &key)?),
            "inputs" => inputs = Some(value),
            _ => return Err(McpError::in_param(Problem::StartKey, &key)),
        }
    }
    let target = match (workflow, module, word) {
        (Some(name), None, None) => Target::Workflow {
            name: WorkflowName::parse(&name)
                .map_err(|_| McpError::in_param(Problem::StartTarget, "workflow"))?,
        },
        (None, Some(module), Some(word)) => Target::Word {
            module: ModuleName::parse(&module)
                .map_err(|_| McpError::in_param(Problem::StartTarget, "module"))?,
            word: command_word(&word)
                .ok_or_else(|| McpError::in_param(Problem::StartTarget, "word"))?,
        },
        _ => return Err(McpError::new(Problem::StartTarget)),
    };
    let mut params = Vec::new();
    if let Some(id) = subject {
        id.parse::<ObjectId>()
            .map_err(|_| McpError::in_param(Problem::SubjectNotId, "subject"))?;
        params.push((ParamName::subject(), Param::Text(id)));
    }
    match inputs {
        None => {}
        Some(Argument::Object(members)) => {
            let mut names = HashSet::new();
            for (name, value) in members {
                if !names.insert(name.clone()) {
                    return Err(McpError::in_param(Problem::DuplicateParam, &name));
                }
                let text = match value {
                    Argument::Text(text) => text,
                    Argument::List(_) => return Err(McpError::in_param(Problem::InputList, &name)),
                    _ => return Err(McpError::in_param(Problem::InputNotText, &name)),
                };
                let place = ParamName::input(&name)
                    .map_err(|_| McpError::in_param(Problem::ParamName, &name))?;
                params.push((place, Param::Text(text)));
            }
        }
        Some(_) => return Err(McpError::in_param(Problem::NotTextOrList, "inputs")),
    }
    Command::new(Mode::Act, target, params).map_err(|error| McpError::command(error, ""))
}

fn text(value: Argument, key: &str) -> Result<String, McpError> {
    match value {
        Argument::Text(text) => Ok(text),
        _ => Err(McpError::in_param(Problem::StartNotText, key)),
    }
}
