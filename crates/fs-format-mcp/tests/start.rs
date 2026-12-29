//! The generic start of a workflow by an MCP call: ONE tool, the act command, nested inputs.
//!
//! Pattern: Conformance rows.

use fs_core_command::{Command, Mode, Param, Target};
use fs_format_command_line::parse as command_line;
use fs_format_mcp::{
    McpError, Problem, SchemaInput, SchemaTarget, read_workflow_start, workflow_start_schema,
};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";

fn start(arguments: &str) -> Result<Command, McpError> {
    read_workflow_start(arguments)
}

fn problem(arguments: &str) -> Problem {
    start(arguments).expect_err(arguments).problem().clone()
}

fn text(value: &str) -> Param {
    Param::Text(value.to_owned())
}

#[test]
fn a_workflow_name_starts_the_act_command_on_the_workflow_target() {
    let command = start(r#"{"workflow":"weekly-review","subject":"01934f5e-7b3c-7a11-8c2d-123456789abc","inputs":{"day":"mon","title":"x"}}"#).unwrap();
    assert_eq!(command.mode(), Mode::Act);
    assert!(
        matches!(command.target(), Target::Workflow { name } if name.as_str() == "weekly-review")
    );
    let by_name = |name: &str| {
        command
            .params()
            .iter()
            .find(|(n, _)| n.as_str() == name)
            .map(|(_, p)| p.clone())
    };
    assert_eq!(by_name("subject"), Some(text(ID)));
    assert_eq!(by_name("input-day"), Some(text("mon")));
    assert_eq!(by_name("input-title"), Some(text("x")));
}

#[test]
fn the_same_start_as_a_command_line_gives_the_same_command() {
    let from_call = start(r#"{"workflow":"weekly-review","inputs":{"day":"mon"}}"#).unwrap();
    let from_line = command_line(["fs:workflow/weekly-review?input-day=mon", "--act"]).unwrap();
    assert_eq!(from_call, from_line);
}

#[test]
fn a_module_with_a_word_starts_the_word_and_a_standards_name_reads_as_the_word() {
    let command = start(r#"{"module":"tasks","word":"createItem"}"#).unwrap();
    assert_eq!(command, command_line(["fs:tasks.create", "--act"]).unwrap());
}

#[test]
fn an_input_can_be_called_subject_and_never_meets_the_subject() {
    let command = start(&format!(
        r#"{{"workflow":"w","subject":"{ID}","inputs":{{"subject":"mine"}}}}"#
    ))
    .unwrap();
    let names: Vec<&str> = command.params().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["input-subject", "subject"]);
}

#[test]
fn exactly_one_way_to_the_workflow() {
    for arguments in [
        "{}",
        r#"{"inputs":{}}"#,
        r#"{"workflow":"w","module":"tasks","word":"create"}"#,
        r#"{"workflow":"w","word":"create"}"#,
        r#"{"module":"tasks"}"#,
        r#"{"word":"create"}"#,
        r#"{"workflow":"Bad Name"}"#,
        r#"{"module":"Tasks","word":"create"}"#,
    ] {
        assert_eq!(problem(arguments), Problem::StartTarget, "{arguments}");
    }
}

#[test]
fn an_unknown_key_a_key_twice_and_a_non_text_target_part_are_refused() {
    assert_eq!(
        problem(r#"{"workflow":"w","extra":"x"}"#),
        Problem::StartKey
    );
    assert_eq!(
        problem(r#"{"workflow":"w","workflow":"w"}"#),
        Problem::DuplicateParam
    );
    assert_eq!(problem(r#"{"workflow":["w"]}"#), Problem::StartNotText);
    assert_eq!(
        problem(r#"{"workflow":"w","subject":1}"#),
        Problem::StartNotText
    );
    assert_eq!(
        problem(r#"{"workflow":"w","subject":"not-an-id"}"#),
        Problem::SubjectNotId
    );
    assert_eq!(problem("[]"), Problem::NotOneObject);
}

#[test]
fn an_input_is_one_level_of_text_a_list_a_number_or_a_nested_object_is_refused() {
    assert_eq!(
        problem(r#"{"workflow":"w","inputs":{"a":["x"]}}"#),
        Problem::InputList
    );
    assert_eq!(
        problem(r#"{"workflow":"w","inputs":{"a":[]}}"#),
        Problem::InputList
    );
    for value in ["1", "true", "null", r#"{"b":"x"}"#] {
        assert_eq!(
            problem(&format!(r#"{{"workflow":"w","inputs":{{"a":{value}}}}}"#)),
            Problem::InputNotText,
            "{value}"
        );
    }
    assert_eq!(
        problem(r#"{"workflow":"w","inputs":"x"}"#),
        Problem::NotTextOrList
    );
    assert_eq!(
        problem(r#"{"workflow":"w","inputs":["x"]}"#),
        Problem::NotTextOrList
    );
}

#[test]
fn an_input_given_twice_or_with_a_bad_name_is_refused_and_no_input_is_a_flat_argument() {
    assert_eq!(
        problem(r#"{"workflow":"w","inputs":{"a":"1","a":"2"}}"#),
        Problem::DuplicateParam
    );
    assert_eq!(
        problem(r#"{"workflow":"w","inputs":{"A":"1"}}"#),
        Problem::ParamName
    );
    assert_eq!(
        problem(r#"{"workflow":"w","inputs":{"a.item":"1"}}"#),
        Problem::ParamName
    );
    let long = "x".repeat(60);
    assert_eq!(
        problem(&format!(r#"{{"workflow":"w","inputs":{{"{long}":"1"}}}}"#)),
        Problem::ParamName
    );
    assert_eq!(
        problem(r#"{"workflow":"w","day":"mon"}"#),
        Problem::StartKey
    );
}

fn input(name: &str, required: bool) -> SchemaInput<'_> {
    SchemaInput { name, required }
}

fn schema(target: SchemaTarget<'_>) -> serde_json::Value {
    serde_json::from_str(&workflow_start_schema(target).unwrap()).unwrap()
}

fn of_one<'a>(inputs: &'a [SchemaInput<'a>]) -> SchemaTarget<'a> {
    SchemaTarget::Workflow {
        name: "weekly-review",
        inputs,
    }
}

#[test]
fn the_schema_of_any_workflow_takes_free_text_inputs_and_says_workflow_xor_module_with_word() {
    let schema = schema(SchemaTarget::Any);
    let inputs = &schema["properties"]["inputs"];
    assert_eq!(inputs["type"], "object");
    assert_eq!(inputs["additionalProperties"]["type"], "string");
    assert!(inputs.get("properties").is_none());
    let mut keys: Vec<&str> = schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, ["inputs", "module", "subject", "word", "workflow"]);
    assert_eq!(schema["oneOf"].as_array().unwrap().len(), 2);
    assert!(schema.get("required").is_none());
}

#[test]
fn the_schema_of_one_workflow_pins_the_target_and_lists_the_declared_inputs() {
    let declared = [input("day", true), input("title", false)];
    let schema = schema(of_one(&declared));
    assert_eq!(schema["properties"]["workflow"]["const"], "weekly-review");
    assert!(
        schema["properties"].get("module").is_none() && schema["properties"].get("word").is_none()
    );
    assert!(schema.get("oneOf").is_none());
    assert_eq!(
        schema["required"],
        serde_json::json!(["workflow", "inputs"])
    );
    let inputs = &schema["properties"]["inputs"];
    assert_eq!(inputs["additionalProperties"], false);
    let names: Vec<&str> = inputs["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(names, ["day", "title"]);
    assert_eq!(inputs["properties"]["day"]["type"], "string");
    assert_eq!(inputs["required"], serde_json::json!(["day"]));
    let none = schema_of_none();
    assert_eq!(none["required"], serde_json::json!(["workflow"]));
    assert!(none["properties"]["inputs"].get("required").is_none());
}

fn schema_of_none() -> serde_json::Value {
    schema(of_one(&[]))
}

fn refused(target: SchemaTarget<'_>) -> Problem {
    workflow_start_schema(target).unwrap_err().problem().clone()
}

#[test]
fn the_schema_refuses_a_bad_or_twice_declared_input_and_a_bad_workflow_name() {
    let bad = [input("A", false)];
    assert_eq!(refused(of_one(&bad)), Problem::ParamName);
    let twice = [input("day", true), input("day", false)];
    assert_eq!(refused(of_one(&twice)), Problem::DuplicateParam);
    let none: [SchemaInput<'_>; 0] = [];
    assert_eq!(
        refused(SchemaTarget::Workflow {
            name: "No Name",
            inputs: &none
        }),
        Problem::StartTarget
    );
}
