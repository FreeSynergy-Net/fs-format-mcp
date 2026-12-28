//! What can be wrong with an MCP tool call.
//!
//! Pattern: Value Object (a closed list of faults, each with the failing parameter when there is one; the refusal text is derived
//! from it, not written by hand).

use std::fmt;

use fs_core_command::{CommandError, FormatName, Refusal, RefusalCode};

use crate::FORMAT_NAME;

/// The longest piece of an offending parameter name kept in a refusal, in bytes.
const PLACE_MAX: usize = 64;

/// One fault of a tool call.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The arguments are longer than [`crate::ARGUMENTS_MAX`].
    ArgumentsTooLong,
    /// The tool is none of the listed words.
    ToolUnknown,
    /// The arguments are not ONE JSON object.
    NotOneObject,
    /// A member name is not a parameter name.
    ParamName,
    /// A member name is given twice.
    DuplicateParam,
    /// A member is neither a text nor a list of texts (a number, a bool, null, an object).
    NotTextOrList,
    /// A list holds an item that is no text (a number, a bool, null, an object, a nested list).
    ListItemNotText,
    /// The start arguments hold a key that is none of `workflow`, `module`, `word`, `subject`, `inputs`.
    StartKey,
    /// The start names no workflow or two ways to one: exactly `workflow`, or `module` together with `word`.
    StartTarget,
    /// A value of the start arguments is not a text where a text is asked (a name, `subject`).
    StartNotText,
    /// `subject` is a text but no object id.
    SubjectNotId,
    /// An input is a list (`input-list`): inputs are texts.
    InputList,
    /// An input is no text (a number, a bool, null, an object).
    InputNotText,
    /// The command refuses what was read (an empty item, a bound, a name twice).
    Command(CommandError),
}

/// A refused tool call: the fault and, where it applies, the parameter it happened in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpError {
    problem: Problem,
    param: Option<String>,
}

impl McpError {
    pub(crate) const fn new(problem: Problem) -> Self {
        Self {
            problem,
            param: None,
        }
    }

    /// The parameter is named in the refusal only when its name is plain printable ASCII: a client may put a value in a key.
    pub(crate) fn in_param(problem: Problem, name: &str) -> Self {
        if !name.bytes().all(|b| b.is_ascii_graphic()) {
            return Self::new(problem);
        }
        let cut = name
            .char_indices()
            .map(|(at, c)| at + c.len_utf8())
            .take_while(|end| *end <= PLACE_MAX)
            .last()
            .unwrap_or(0);
        Self {
            problem,
            param: (!name.is_empty()).then(|| name[..cut].to_owned()),
        }
    }

    pub(crate) fn command(error: CommandError, name: &str) -> Self {
        Self::in_param(Problem::Command(error), name)
    }

    /// The fault.
    #[must_use]
    pub const fn problem(&self) -> &Problem {
        &self.problem
    }

    /// The parameter it failed in, when there is one.
    #[must_use]
    pub fn param(&self) -> Option<&str> {
        self.param.as_deref()
    }

    /// The refusal `mcp-syntax` with the failing place as its detail.
    ///
    /// # Panics
    /// Never: the format name is a fixed kebab word.
    #[must_use]
    pub fn refusal(&self) -> Refusal {
        let format = FormatName::parse(FORMAT_NAME).expect("a kebab format name");
        Refusal {
            code: RefusalCode::FormatSyntax(format),
            detail: Some(self.to_string()),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArgumentsTooLong => f.write_str("the arguments are too long"),
            Self::ToolUnknown => f.write_str("no such tool"),
            Self::NotOneObject => f.write_str("the arguments are not one JSON object"),
            Self::ParamName => f.write_str("parameter name"),
            Self::DuplicateParam => f.write_str("parameter given twice"),
            Self::NotTextOrList => f.write_str("a parameter is neither a text nor a list of texts"),
            Self::ListItemNotText => f.write_str("a list item is not a text"),
            Self::StartKey => f.write_str("unknown key of the start arguments"),
            Self::StartTarget => f.write_str(
                "the start names `workflow`, or `module` with `word`, not both and not neither",
            ),
            Self::StartNotText => f.write_str("a value of the start arguments is not a text"),
            Self::SubjectNotId => f.write_str("the subject is not an object id"),
            Self::InputList => f.write_str("an input is a list"),
            Self::InputNotText => f.write_str("an input is not a text"),
            Self::Command(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for McpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.problem.fmt(f)?;
        match &self.param {
            Some(name) => write!(f, " (parameter `{name}`)"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for McpError {}
