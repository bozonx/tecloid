//! Built-in macros — globally available macros that resolve
//! `builtin:<id>` at runtime regardless of the active keymap preset.
//!
//! Built-in and user macros have independent action namespaces. Steps use
//! `sys:` shortcuts for clipboard, word and line movement, so the macros
//! follow the OS (Cmd and Option chords on macOS), the keyboard layout and
//! terminal windows like those actions.

pub struct BuiltinMacro {
    pub id: &'static str,
    /// English display name.
    pub name: &'static str,
    pub steps: &'static [&'static str],
}

pub const BUILTIN_MACROS: &[BuiltinMacro] = &[
    // Navigation
    BuiltinMacro {
        id: "moveToPreviousLineStart",
        name: "Move to previous line start",
        steps: &["ArrowUp", "sys:moveToLineStart"],
    },
    BuiltinMacro {
        id: "moveToPreviousLineEnd",
        name: "Move to previous line end",
        steps: &["ArrowUp", "sys:moveToLineEnd"],
    },
    BuiltinMacro {
        id: "moveToNextLineStart",
        name: "Move to next line start",
        steps: &["ArrowDown", "sys:moveToLineStart"],
    },
    BuiltinMacro {
        id: "moveToNextLineEnd",
        name: "Move to next line end",
        steps: &["ArrowDown", "sys:moveToLineEnd"],
    },
    BuiltinMacro {
        id: "move5LinesUp",
        name: "Move 5 lines up",
        steps: &["ArrowUp", "ArrowUp", "ArrowUp", "ArrowUp", "ArrowUp"],
    },
    BuiltinMacro {
        id: "move5LinesDown",
        name: "Move 5 lines down",
        steps: &[
            "ArrowDown",
            "ArrowDown",
            "ArrowDown",
            "ArrowDown",
            "ArrowDown",
        ],
    },
    // Inserting and duplicating
    BuiltinMacro {
        id: "insertEmptyLineAbove",
        name: "Insert empty line above",
        steps: &["sys:moveToLineStart", "Enter", "ArrowUp"],
    },
    BuiltinMacro {
        id: "insertEmptyLineBelow",
        name: "Insert empty line below",
        steps: &["sys:moveToLineEnd", "Enter"],
    },
    BuiltinMacro {
        id: "duplicateLine",
        name: "Duplicate line",
        steps: &[
            "sys:moveToLineEnd",
            "sys:selectToLineStart",
            "sys:copy",
            "sys:moveToLineEnd",
            "Enter",
            "sys:paste",
        ],
    },
    BuiltinMacro {
        id: "pasteOnNewLineAbove",
        name: "Paste on new line above",
        steps: &["sys:moveToLineStart", "Enter", "ArrowUp", "sys:paste"],
    },
    BuiltinMacro {
        id: "pasteOnNewLineBelow",
        name: "Paste on new line below",
        steps: &["sys:moveToLineEnd", "Enter", "sys:paste"],
    },
    BuiltinMacro {
        id: "insertSpaceAfterNextChar",
        name: "Insert space after next character",
        steps: &["ArrowRight", "Space"],
    },
    // Selection
    BuiltinMacro {
        id: "selectWord",
        name: "Select word",
        steps: &["sys:moveWordRight", "sys:selectWordLeft"],
    },
    BuiltinMacro {
        id: "selectLineText",
        name: "Select line text",
        steps: &["sys:moveToLineStart", "sys:selectToLineEnd"],
    },
    BuiltinMacro {
        id: "select5LinesUp",
        name: "Select 5 lines up",
        steps: &[
            "Shift+ArrowUp",
            "Shift+ArrowUp",
            "Shift+ArrowUp",
            "Shift+ArrowUp",
            "Shift+ArrowUp",
        ],
    },
    BuiltinMacro {
        id: "select5LinesDown",
        name: "Select 5 lines down",
        steps: &[
            "Shift+ArrowDown",
            "Shift+ArrowDown",
            "Shift+ArrowDown",
            "Shift+ArrowDown",
            "Shift+ArrowDown",
        ],
    },
    // Copy
    BuiltinMacro {
        id: "copyWord",
        name: "Copy word",
        steps: &[
            "sys:moveWordRight",
            "sys:selectWordLeft",
            "sys:copy",
            "ArrowLeft",
        ],
    },
    BuiltinMacro {
        id: "copyToLineStart",
        name: "Copy to line start",
        steps: &["sys:selectToLineStart", "sys:copy", "sys:moveToLineStart"],
    },
    BuiltinMacro {
        id: "copyToLineEnd",
        name: "Copy to line end",
        steps: &["sys:selectToLineEnd", "sys:copy", "sys:moveToLineEnd"],
    },
    BuiltinMacro {
        id: "copyLineText",
        name: "Copy line text",
        steps: &[
            "sys:moveToLineStart",
            "sys:selectToLineEnd",
            "sys:copy",
            "sys:moveToLineStart",
        ],
    },
    // Cut
    BuiltinMacro {
        id: "cutWord",
        name: "Cut word",
        steps: &["sys:moveWordRight", "sys:selectWordLeft", "sys:cut"],
    },
    BuiltinMacro {
        id: "cutToLineStart",
        name: "Cut to line start",
        steps: &["sys:selectToLineStart", "sys:cut"],
    },
    BuiltinMacro {
        id: "cutToLineEnd",
        name: "Cut to line end",
        steps: &["sys:selectToLineEnd", "sys:cut"],
    },
    BuiltinMacro {
        id: "cutLineText",
        name: "Cut line text",
        steps: &["sys:moveToLineStart", "sys:selectToLineEnd", "sys:cut"],
    },
    BuiltinMacro {
        id: "cutWholeLine",
        name: "Cut whole line",
        steps: &[
            "sys:moveToLineStart",
            "sys:selectToLineEnd",
            "sys:cut",
            "Delete",
        ],
    },
    // Replace with clipboard
    BuiltinMacro {
        id: "replaceWordWithClipboard",
        name: "Replace word with clipboard",
        steps: &["sys:moveWordRight", "sys:selectWordLeft", "sys:paste"],
    },
    BuiltinMacro {
        id: "replaceToLineStartWithClipboard",
        name: "Replace text to line start with clipboard",
        steps: &["sys:selectToLineStart", "sys:paste"],
    },
    BuiltinMacro {
        id: "replaceToLineEndWithClipboard",
        name: "Replace text to line end with clipboard",
        steps: &["sys:selectToLineEnd", "sys:paste"],
    },
    BuiltinMacro {
        id: "replaceLineTextWithClipboard",
        name: "Replace line text with clipboard",
        steps: &["sys:moveToLineStart", "sys:selectToLineEnd", "sys:paste"],
    },
];

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::BUILTIN_MACROS;
    use crate::mapper::action::parse_action;

    #[test]
    fn all_builtin_macros_have_valid_steps() {
        use crate::config::actions::{Action, is_shortcut_system_action};
        for m in BUILTIN_MACROS {
            for step in m.steps {
                let valid = match Action::parse(Some(step)) {
                    // Only shortcuts: desktop actions are in development.
                    Action::System(id) => is_shortcut_system_action(&id),
                    _ => parse_action(step).is_some(),
                };
                assert!(valid, "built-in macro {} has invalid step: {}", m.id, step);
            }
        }
    }

    #[test]
    fn all_builtin_macro_ids_are_non_empty_and_unique() {
        let mut ids = std::collections::HashSet::new();
        for m in BUILTIN_MACROS {
            assert!(!m.id.is_empty(), "built-in macro id cannot be empty");
            assert!(ids.insert(m.id), "duplicate built-in macro id: {}", m.id);
        }
    }
}
