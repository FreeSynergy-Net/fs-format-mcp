# fs-format-mcp

The MCP tool call as a notation of the one command. A tool is named like its word with the dot written as a dash (`workflow-run-status` is `workflow.run-status`); the arguments are ONE JSON object whose members are texts (a string) or lists (an array of strings, `[]` is the empty list). Anything else is refused: a number, a bool, null, an object, a nested array, a non-string list item, an empty list item, a member given twice, a member name that is no kebab word. A tool name is read only against the words the host lists (`Tools`): the format never guesses where the module ends and the word begins, and a list in which two words spell one tool name (`a-b.c` and `a.b-c`, or a word twice) is refused when `Tools::new` makes it, so the host never offers a name it cannot read back. The call is an act (`Mode::Act`).

The format checks syntax only: whether the word is allowed is the door. It never acts.

Developed with AI participation (Claude Code, Anthropic).
