//! The words the host lists as tools, and the one reading of a tool name.
//!
//! Pattern: Value Object - the host's data (which words are tools); the format holds no word of its own.

use std::collections::HashSet;
use std::fmt;

use fs_core_command::Target;
use fs_format_synonyms::command_word;
use fs_core_value::{CheckedName, CommandWord, ModuleName};

/// The words a host lists as MCP tools.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tools {
    words: Vec<(ModuleName, CommandWord)>,
}

impl Tools {
    /// The listed words, as module and word.
    ///
    /// # Errors
    /// [`ToolsError`] when two listed words spell ONE tool name (an exact duplicate, or `a-b.c` next to `a.b-c`: the dash is also
    /// inside names), so the host never lists a name it cannot read back.
    pub fn new(words: Vec<(ModuleName, CommandWord)>) -> Result<Self, ToolsError> {
        let mut names = HashSet::new();
        for (module, word) in &words {
            let tool = Self::tool_name(module, word);
            if !names.insert(tool.clone()) {
                return Err(ToolsError { tool });
            }
        }
        Ok(Self { words })
    }

    /// The tool name of a word: module and word joined by a dash (`workflow-run-status`).
    #[must_use]
    pub fn tool_name(module: &ModuleName, word: &CommandWord) -> String {
        format!("{}-{}", module.as_str(), word.as_str())
    }

    /// The listed word a tool name spells, if any. The exact spelling (`tasks-create`) wins; otherwise the part after
    /// `<module>-` may be a standard's name (`tasks-createItem`, any case) that the synonym catalog resolves to the listed word,
    /// the same way a target text does. A name that more than one listed word would read through the catalog is not read.
    pub(crate) fn spelled(&self, tool: &str) -> Option<Target> {
        let target = |module: &ModuleName, word: &CommandWord| Target::Word {
            module: module.clone(),
            word: word.clone(),
        };
        if let Some((module, word)) = self
            .words
            .iter()
            .find(|(module, word)| Self::tool_name(module, word) == tool)
        {
            return Some(target(module, word));
        }
        let mut through_catalog = self.words.iter().filter(|(module, word)| {
            tool.strip_prefix(module.as_str())
                .and_then(|rest| rest.strip_prefix('-'))
                .and_then(command_word)
                .is_some_and(|read| &read == word)
        });
        match (through_catalog.next(), through_catalog.next()) {
            (Some((module, word)), None) => Some(target(module, word)),
            _ => None,
        }
    }
}

/// The list holds two words that spell one tool name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolsError {
    tool: String,
}

impl ToolsError {
    /// The tool name that two listed words spell.
    #[must_use]
    pub fn tool(&self) -> &str {
        &self.tool
    }
}

impl fmt::Display for ToolsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "two listed words spell the tool name `{}`", self.tool)
    }
}

impl std::error::Error for ToolsError {}
