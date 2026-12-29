//! The input schema of the ONE tool that starts a workflow.
//!
//! Pattern: Builder - the host hands the declared inputs of the workflows; this writes the JSON schema of the tool arguments the
//! reader [`crate::read_workflow_start`] accepts, so a client sees the reader's rules: `subject` as text, `inputs` as ONE object
//! with one text property per declared input and no other property (the declared required ones listed as `required`), and the
//! target either the free pair (`workflow` XOR `module` with `word`) or, for the tool of one workflow, `workflow` pinned as a constant.

use fs_core_command::ParamName;
use serde_json::{Map, Value, json};

use crate::error::{McpError, Problem};

/// One declared input of a workflow: its plain name (no `input-` prefix) and whether a start must give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaInput<'a> {
    /// The plain name of the input.
    pub name: &'a str,
    /// A start without it is refused by the host.
    pub required: bool,
}

/// What the tool may start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaTarget<'a> {
    /// Any workflow: `workflow` XOR `module` with `word`, as the reader takes it. The inputs are free (an object of texts): which
    /// ones exist depends on the workflow chosen, so no list is declared.
    Any,
    /// The tool of ONE workflow: `workflow` is this constant, `module` and `word` are not offered, and the declared inputs are
    /// listed (the required ones marked).
    Workflow {
        /// The workflow name.
        name: &'a str,
        /// Its declared inputs.
        inputs: &'a [SchemaInput<'a>],
    },
}

/// The JSON input schema of the start tool.
///
/// # Errors
/// An [`McpError`]: `ParamName` for an input name that is no parameter name, `DuplicateParam` for an input declared twice (never
/// folded), `StartTarget` for a pinned workflow that is no workflow name.
pub fn workflow_start_schema(target: SchemaTarget<'_>) -> Result<String, McpError> {
    let text = json!({ "type": "string" });
    let mut schema = json!({
        "type": "object",
        "properties": { "subject": { "type": "string", "description": "an object id" } },
        "additionalProperties": false
    });
    match target {
        SchemaTarget::Any => {
            schema["properties"]["workflow"] = text.clone();
            schema["properties"]["module"] = text.clone();
            schema["properties"]["word"] = text.clone();
            schema["properties"]["inputs"] =
                json!({ "type": "object", "additionalProperties": text });
            schema["oneOf"] = json!([
                { "required": ["workflow"], "not": { "anyOf": [{ "required": ["module"] }, { "required": ["word"] }] } },
                { "required": ["module", "word"], "not": { "required": ["workflow"] } }
            ]);
        }
        SchemaTarget::Workflow { name, inputs } => {
            fs_core_command::WorkflowName::parse(name)
                .map_err(|_| McpError::in_param(Problem::StartTarget, "workflow"))?;
            let (inputs_schema, some_required) = inputs_schema(inputs)?;
            schema["properties"]["workflow"] = json!({ "const": name });
            schema["properties"]["inputs"] = inputs_schema;
            schema["required"] = if some_required {
                json!(["workflow", "inputs"])
            } else {
                json!(["workflow"])
            };
        }
    }
    Ok(schema.to_string())
}

fn inputs_schema(inputs: &[SchemaInput<'_>]) -> Result<(Value, bool), McpError> {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for input in inputs {
        ParamName::input(input.name)
            .map_err(|_| McpError::in_param(Problem::ParamName, input.name))?;
        if properties
            .insert(input.name.to_owned(), json!({ "type": "string" }))
            .is_some()
        {
            return Err(McpError::in_param(Problem::DuplicateParam, input.name));
        }
        if input.required {
            required.push(Value::String(input.name.to_owned()));
        }
    }
    let some_required = !required.is_empty();
    let mut schema =
        json!({ "type": "object", "properties": properties, "additionalProperties": false });
    if some_required {
        schema["required"] = Value::Array(required);
    }
    Ok((schema, some_required))
}
