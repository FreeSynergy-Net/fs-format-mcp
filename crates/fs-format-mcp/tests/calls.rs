//! The MCP tool call: names against the listed words, texts and lists, every refusal, and the same bytes as the command line.
//!
//! Pattern: Conformance rows (the surfaces-mcp-call and surfaces-list-mcp-call rows of the format side).

use fs_core_command::{Command, Mode, Param, ParamList, ParamName, encode};
use fs_format_command_line::parse as command_line;
use fs_format_mcp::{ARGUMENTS_MAX, McpError, Problem, Tools, read_tool_call};
use fs_core_value::{CheckedName, CommandWord, ModuleName};

fn tools() -> Tools {
    let word = |m: &str, w: &str| {
        (
            ModuleName::parse(m).unwrap(),
            CommandWord::parse(w).unwrap(),
        )
    };
    Tools::new(vec![
        word("tasks", "sync"),
        word("workflow", "run-status"),
        word("a-b", "c"),
    ])
    .unwrap()
}

fn call(tool: &str, arguments: &str) -> Result<Command, McpError> {
    read_tool_call(tool, arguments, &tools())
}

fn problem(tool: &str, arguments: &str) -> Problem {
    call(tool, arguments)
        .expect_err(arguments)
        .problem()
        .clone()
}

fn name(text: &str) -> ParamName {
    ParamName::parse(text).unwrap()
}

fn list(items: &[&str]) -> Param {
    Param::List(ParamList::new(items.iter().map(|i| (*i).to_owned()).collect()).unwrap())
}

#[test]
fn a_tool_call_gives_the_same_command_as_the_command_line() {
    let from_line = command_line([
        "fs:tasks.sync?programs.item=a&programs.item=b&since=3",
        "--act",
    ])
    .unwrap();
    let from_call = call("tasks-sync", r#"{"programs":["a","b"],"since":"3"}"#).unwrap();
    assert_eq!(from_call, from_line);
    assert_eq!(
        encode(&from_call).unwrap(),
        encode(&from_line).unwrap(),
        "the same canonical bytes"
    );
    assert_eq!(from_call.mode(), Mode::Act);
}

#[test]
fn a_dash_in_the_word_reads_against_the_listed_words() {
    let command = call("workflow-run-status", r#"{"run":"r1"}"#).unwrap();
    assert_eq!(
        command,
        command_line(["fs:workflow.run-status?run=r1", "--act"]).unwrap()
    );
}

#[test]
fn an_unlisted_tool_is_refused() {
    assert_eq!(problem("tasks-nothing", "{}"), Problem::ToolUnknown);
    assert_eq!(problem("tasks.sync", "{}"), Problem::ToolUnknown);
    assert_eq!(problem("", "{}"), Problem::ToolUnknown);
    assert_eq!(problem("a-b", "{}"), Problem::ToolUnknown);
}

#[test]
fn a_list_in_which_two_words_spell_one_tool_name_is_refused_and_names_the_clash() {
    let word = |m: &str, w: &str| {
        (
            ModuleName::parse(m).unwrap(),
            CommandWord::parse(w).unwrap(),
        )
    };
    let clash = Tools::new(vec![word("a-b", "c"), word("x", "y"), word("a", "b-c")]).unwrap_err();
    assert_eq!(clash.tool(), "a-b-c");
    assert!(clash.to_string().contains("a-b-c"));
    let twice = Tools::new(vec![word("tasks", "sync"), word("tasks", "sync")]).unwrap_err();
    assert_eq!(twice.tool(), "tasks-sync");
    assert!(Tools::new(Vec::new()).is_ok());
}

#[test]
fn one_item_many_items_and_the_empty_list_keep_their_order_and_differ_from_absent() {
    let params = |arguments: &str| call("tasks-sync", arguments).unwrap().params().to_vec();
    assert_eq!(params(r#"{"p":["a"]}"#), vec![(name("p"), list(&["a"]))]);
    assert_eq!(
        params(r#"{"p":["a","b"]}"#),
        vec![(name("p"), list(&["a", "b"]))]
    );
    assert_ne!(params(r#"{"p":["a","b"]}"#), params(r#"{"p":["b","a"]}"#));
    assert_eq!(params(r#"{"p":[]}"#), vec![(name("p"), list(&[]))]);
    assert_eq!(params("{}"), Vec::new());
}

#[test]
fn a_member_that_is_not_a_text_or_a_list_of_texts_is_refused() {
    for value in ["1", "1.5", "true", "null", r#"{"a":1}"#] {
        assert_eq!(
            problem("tasks-sync", &format!(r#"{{"p":{value}}}"#)),
            Problem::NotTextOrList,
            "{value}"
        );
    }
    for item in ["1", "true", "null", r#"{"a":1}"#, r#"["x"]"#] {
        assert_eq!(
            problem("tasks-sync", &format!(r#"{{"p":["a",{item}]}}"#)),
            Problem::ListItemNotText,
            "{item}"
        );
    }
}

#[test]
fn an_empty_item_is_refused_and_never_a_one_item_list() {
    assert!(matches!(
        problem("tasks-sync", r#"{"p":[""]}"#),
        Problem::Command(_)
    ));
    assert!(matches!(
        problem("tasks-sync", r#"{"p":["a",""]}"#),
        Problem::Command(_)
    ));
}

#[test]
fn a_member_given_twice_a_bad_name_and_a_non_object_are_refused() {
    assert_eq!(
        problem("tasks-sync", r#"{"p":"a","p":"b"}"#),
        Problem::DuplicateParam
    );
    assert_eq!(
        problem("tasks-sync", r#"{"p":["a"],"p":["b"]}"#),
        Problem::DuplicateParam
    );
    assert_eq!(problem("tasks-sync", r#"{"P":"a"}"#), Problem::ParamName);
    assert_eq!(
        problem("tasks-sync", r#"{"a.item":"a"}"#),
        Problem::ParamName
    );
    for arguments in ["", "[]", "\"x\"", "1", "null", "{", r#"{"p":"a"} x"#] {
        assert_eq!(
            problem("tasks-sync", arguments),
            Problem::NotOneObject,
            "{arguments:?}"
        );
    }
}

#[test]
fn a_list_over_a_limit_is_refused_by_the_commands_own_code_and_never_cut() {
    let many: Vec<String> = (0..300).map(|n| format!("\"{n}\"")).collect();
    assert!(matches!(
        problem("tasks-sync", &format!(r#"{{"p":[{}]}}"#, many.join(","))),
        Problem::Command(_)
    ));
    let long = "x".repeat(300);
    assert!(matches!(
        problem("tasks-sync", &format!(r#"{{"p":["{long}"]}}"#)),
        Problem::Command(_)
    ));
    let huge = format!(r#"{{"p":"{}"}}"#, "x".repeat(ARGUMENTS_MAX));
    assert_eq!(problem("tasks-sync", &huge), Problem::ArgumentsTooLong);
}

#[test]
fn a_bad_member_name_is_echoed_only_when_it_is_plain_printable() {
    let place = |arguments: &str| {
        call("tasks-sync", arguments)
            .unwrap_err()
            .param()
            .map(str::to_owned)
    };
    assert_eq!(place(r#"{"Bad":"a"}"#).as_deref(), Some("Bad"));
    assert_eq!(
        place("{\"sk-secret value\":\"a\"}"),
        None,
        "a space is not plain"
    );
    assert_eq!(place("{\"p\\u202eq\":\"a\"}"), None);
    assert_eq!(place("{\"p\\nq\":\"a\"}"), None);
    assert_eq!(place("{\"pé\":\"a\"}"), None);
}

#[test]
fn the_refusal_names_the_format_and_the_parameter_never_the_value() {
    let error = call("tasks-sync", r#"{"p":["secret",7]}"#).unwrap_err();
    let text = error.to_string();
    assert!(text.contains("`p`") && !text.contains("secret"), "{text}");
    assert_eq!(error.param(), Some("p"));
    assert!(error.refusal().detail.is_some());
}

#[test]
fn a_standards_name_resolves_through_the_synonym_catalog_like_a_target_text() {
    let by_name = call("tasks-createItem", r#"{"p":"a"}"#);
    let tools = Tools::new(vec![(
        ModuleName::parse("tasks").unwrap(),
        CommandWord::parse("create").unwrap(),
    )])
    .unwrap();
    let listed = read_tool_call("tasks-createItem", r#"{"p":"a"}"#, &tools).unwrap();
    assert_eq!(
        listed,
        read_tool_call("tasks-create", r#"{"p":"a"}"#, &tools).unwrap()
    );
    assert_eq!(
        listed,
        command_line(["fs:tasks.createItem?p=a", "--act"]).unwrap()
    );
    assert_eq!(
        read_tool_call("tasks-CREATEITEM", "{}", &tools).unwrap(),
        read_tool_call("tasks-create", "{}", &tools).unwrap(),
        "case is folded like in a target text"
    );
    assert!(
        by_name.is_err(),
        "the word is not listed in the default tools"
    );
    assert!(
        read_tool_call("tasks-deleteObject", "{}", &tools).is_err(),
        "a synonym of an unlisted word is not read"
    );
    assert!(read_tool_call("other-createItem", "{}", &tools).is_err());
}
