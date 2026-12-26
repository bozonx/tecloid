//! Strict catalog checks shared by the build script and regression tests.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub context: String,
    pub source: String,
    pub plural: Option<String>,
    pub translations: Vec<String>,
    pub fuzzy: bool,
}

/// Multiline translations start with an empty msgstr, as emitted by gettext.
/// This also catches stale continuations left after replacing a translation
/// with a complete one-line value.
pub fn validate_po_wrapping(text: &str) -> Result<(), String> {
    let mut complete_translation = false;
    for (line_number, line) in text.lines().enumerate() {
        let line = line.trim();
        if complete_translation && line.starts_with('"') {
            return Err(format!(
                "line {}: multiline translation must start with an empty msgstr",
                line_number + 1
            ));
        }
        complete_translation = line.starts_with("msgstr")
            && line
                .split_once(' ')
                .is_some_and(|(_, value)| value != "\"\"");
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Token {
    String(String),
    Word(String),
    Symbol(char),
}

// Tokenize strings and comments rather than searching raw text: translator
// context and multiline @tr calls must have the same coverage as simple calls.
fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let mut chars = text.chars().peekable();
    let mut out = Vec::new();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => {
                chars.next();
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut depth = 1;
                while let Some(c) = chars.next() {
                    if c == '/' && chars.peek() == Some(&'*') {
                        chars.next();
                        depth += 1;
                    } else if c == '*' && chars.peek() == Some(&'/') {
                        chars.next();
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                }
                if depth != 0 {
                    return Err("unterminated comment".into());
                }
            }
            '"' => {
                let mut value = String::new();
                let mut closed = false;
                while let Some(c) = chars.next() {
                    match c {
                        '"' => {
                            closed = true;
                            break;
                        }
                        '\\' => match chars.next() {
                            Some('n') => value.push('\n'),
                            Some('t') => value.push('\t'),
                            Some('r') => value.push('\r'),
                            Some('"') => value.push('"'),
                            Some('\\') => value.push('\\'),
                            Some('u') if chars.next() == Some('{') => {
                                let hex: String =
                                    chars.by_ref().take_while(|c| *c != '}').collect();
                                let code =
                                    u32::from_str_radix(&hex, 16).map_err(|e| e.to_string())?;
                                value.push(char::from_u32(code).ok_or("invalid Unicode escape")?);
                            }
                            _ => return Err("unsupported string escape".into()),
                        },
                        c => value.push(c),
                    }
                }
                if !closed {
                    return Err("unterminated string".into());
                }
                out.push(Token::String(value));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut word = String::from(c);
                while chars
                    .peek()
                    .is_some_and(|c| c.is_alphanumeric() || *c == '_')
                {
                    word.push(chars.next().ok_or("missing character")?);
                }
                out.push(Token::Word(word));
            }
            c if c.is_whitespace() => {}
            c => out.push(Token::Symbol(c)),
        }
    }
    Ok(out)
}

fn placeholders(text: &str) -> Result<BTreeMap<String, usize>, String> {
    let mut out = BTreeMap::new();
    let mut implicit_index = 0;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if (c == '{' || c == '}') && chars.peek() == Some(&c) {
            chars.next();
        } else if c == '{' {
            let mut name = String::new();
            let mut closed = false;
            for c in chars.by_ref() {
                if c == '}' {
                    closed = true;
                    break;
                }
                if c == '{' {
                    return Err(format!("invalid placeholder in {text:?}"));
                }
                name.push(c);
            }
            if !closed {
                return Err(format!("unclosed placeholder in {text:?}"));
            }
            let name = if name.is_empty() {
                let index = implicit_index;
                implicit_index += 1;
                index.to_string()
            } else if let Ok(index) = name.trim().parse::<usize>() {
                index.to_string()
            } else {
                name.trim().to_owned()
            };
            *out.entry(name).or_default() += 1;
        } else if c == '}' {
            return Err(format!("unmatched brace in {text:?}"));
        }
    }
    Ok(out)
}

#[cfg(test)]
pub fn validate(
    entries: &[Entry],
    slint: &[(&str, &str)],
    rust_messages: &[(&str, &str)],
    rust_ids: &str,
    locale: &str,
) -> Result<(), String> {
    validate_catalog(entries, slint, rust_messages, rust_ids, locale, 3, true)
}

pub fn validate_catalog(
    entries: &[Entry],
    slint: &[(&str, &str)],
    rust_messages: &[(&str, &str)],
    rust_ids: &str,
    locale: &str,
    plural_count: usize,
    reject_unchanged: bool,
) -> Result<(), String> {
    let mut catalog = BTreeMap::new();
    for entry in entries {
        let key = (entry.context.as_str(), entry.source.as_str());
        if catalog.insert(key, entry).is_some() {
            return Err(format!("duplicate translation: {key:?}"));
        }
        if entry.fuzzy {
            return Err(format!("fuzzy translation: {key:?}"));
        }
        let count = if entry.plural.is_some() {
            plural_count
        } else {
            1
        };
        if entry.translations.len() != count
            || entry.translations.iter().any(|s| s.trim().is_empty())
        {
            return Err(format!("empty or incomplete translation: {key:?}"));
        }
        let expected = placeholders(&entry.source)?;
        if let Some(plural) = &entry.plural
            && placeholders(plural)? != expected
        {
            return Err(format!("plural source placeholders differ: {key:?}"));
        }
        for translated in &entry.translations {
            // Product names, key names and executable names intentionally match EN.
            if reject_unchanged
                && translated == &entry.source
                && entry.source.chars().any(char::is_alphabetic)
                && !matches!(
                    entry.source.as_str(),
                    "PgUp/PgDn · {}/{}"
                        | "Tecloid"
                        | "KDE"
                        | "XDG"
                        | "Keymap"
                        | "Keymap: {}"
                        | "F1–F24"
                        | "ID"
                        | "E-ink"
                        | "QWERTY"
                        | "libei"
                        | "NotifyKeyboardKeycode"
                        | "GNOME CommitText"
                        | "EIS (ei_text.utf8)"
                        | "XTest (xdotool)"
                        | "ydotool"
                        | "xdotool"
                )
            {
                return Err(format!("untranslated source text: {key:?}"));
            }
            if placeholders(translated)? != expected {
                return Err(format!("translation placeholders differ: {key:?}"));
            }
        }
    }
    for (file, text) in slint {
        let ts = tokens(text)?;
        for window in ts.windows(3) {
            if let [Token::Word(property), Token::Symbol(':'), Token::String(value)] = window
                && matches!(property.as_str(), "text" | "label" | "title")
                && value.chars().filter(|c| c.is_alphabetic()).count() > 1
                // Font-metric probe and the literal action syntax shown as data.
                && !matches!(value.as_str(), "Ag" | "text:")
                // This hidden developer switch deliberately has a fixed English label.
                && !(file.ends_with("settings-page.slint") && value == "In development features")
            {
                return Err(format!("{file}: literal UI text outside @tr: {value:?}"));
            }
        }
        for (i, window) in ts.windows(3).enumerate() {
            if window
                != [
                    Token::Symbol('@'),
                    Token::Word("tr".into()),
                    Token::Symbol('('),
                ]
            {
                continue;
            }
            let mut at = i + 3;
            let Some(Token::String(first)) = ts.get(at) else {
                return Err(format!("{file}: @tr requires a literal"));
            };
            at += 1;
            let (context, source) = if ts.get(at) == Some(&Token::Symbol('='))
                && ts.get(at + 1) == Some(&Token::Symbol('>'))
            {
                at += 2;
                let Some(Token::String(source)) = ts.get(at) else {
                    return Err(format!("{file}: missing contextual source"));
                };
                at += 1;
                (first.as_str(), source.as_str())
            } else {
                ("", first.as_str())
            };
            let entry = catalog
                .get(&(context, source))
                .ok_or_else(|| format!("{file}: missing translation: {context:?} {source:?}"))?;
            let plural = if ts.get(at) == Some(&Token::Symbol('|')) {
                let Some(Token::String(plural)) = ts.get(at + 1) else {
                    return Err(format!("{file}: missing plural source"));
                };
                Some(plural.as_str())
            } else {
                None
            };
            if entry.plural.as_deref() != plural {
                return Err(format!("{file}: plural declaration differs: {source:?}"));
            }
        }
    }
    for (_, source) in rust_messages {
        let entry = catalog
            .get(&("", *source))
            .ok_or_else(|| format!("missing Rust translation: {source:?}"))?;
        if entry.plural.is_some() {
            return Err(format!("Rust message must be singular: {source:?}"));
        }
    }
    let handlers: BTreeSet<_> = tokens(locale)?
        .windows(6)
        .filter_map(|w| match w {
            [
                Token::Word(object),
                Token::Symbol('.'),
                Token::Word(property),
                Token::Symbol('='),
                Token::Symbol('='),
                Token::String(id),
            ] if object == "m" && property == "id" => Some(id.clone()),
            _ => None,
        })
        .collect();
    for token in tokens(rust_ids)? {
        if let Token::String(id) = token
            && !handlers.contains(&id)
        {
            return Err(format!("missing Locale.text handler: {id:?}"));
        }
    }
    Ok(())
}

/// Reject catalog entries and `Locale.text()` handlers that are no longer used.
pub fn validate_no_orphans(
    entries: &[Entry],
    slint: &[(&str, &str)],
    rust_messages: &[(&str, &str)],
    rust_ids: &str,
    rust_source: &str,
    locale: &str,
) -> Result<(), String> {
    let mut used = BTreeSet::new();
    for (_, text) in slint {
        let ts = tokens(text)?;
        for (i, window) in ts.windows(3).enumerate() {
            if window
                != [
                    Token::Symbol('@'),
                    Token::Word("tr".into()),
                    Token::Symbol('('),
                ]
            {
                continue;
            }
            let at = i + 3;
            let Some(Token::String(first)) = ts.get(at) else {
                continue;
            };
            let (context, source) = if ts.get(at + 1) == Some(&Token::Symbol('='))
                && ts.get(at + 2) == Some(&Token::Symbol('>'))
            {
                let Some(Token::String(source)) = ts.get(at + 3) else {
                    continue;
                };
                (first.clone(), source.clone())
            } else {
                (String::new(), first.clone())
            };
            used.insert((context, source));
        }
    }
    for (_, source) in rust_messages {
        used.insert((String::new(), (*source).to_owned()));
    }
    for entry in entries {
        if !used.contains(&(entry.context.clone(), entry.source.clone())) {
            return Err(format!(
                "unused translation: ({:?}, {:?})",
                entry.context, entry.source
            ));
        }
    }

    let id_tokens = tokens(rust_ids)?;
    let mut emitted: BTreeSet<String> = id_tokens
        .iter()
        .filter_map(|token| match token {
            Token::String(id) if !id.is_empty() => Some(id.clone()),
            _ => None,
        })
        .collect();
    let referenced_words: BTreeSet<&str> = id_tokens
        .iter()
        .filter_map(|token| match token {
            Token::Word(word) => Some(word.as_str()),
            _ => None,
        })
        .collect();
    for window in tokens(rust_source)?.windows(7) {
        if let [
            Token::Word(kw),
            Token::Word(name),
            Token::Symbol(':'),
            Token::Symbol('&'),
            Token::Word(ty),
            Token::Symbol('='),
            Token::String(value),
        ] = window
            && kw == "const"
            && ty == "str"
            && referenced_words.contains(name.as_str())
            && !value.is_empty()
        {
            emitted.insert(value.clone());
        }
    }
    let handlers: BTreeSet<_> = tokens(locale)?
        .windows(6)
        .filter_map(|w| match w {
            [
                Token::Word(object),
                Token::Symbol('.'),
                Token::Word(property),
                Token::Symbol('='),
                Token::Symbol('='),
                Token::String(id),
            ] if object == "m" && property == "id" && !id.is_empty() => Some(id.clone()),
            _ => None,
        })
        .collect();
    for id in handlers {
        if !emitted.contains(&id) {
            return Err(format!("unused Locale.text handler: {id:?}"));
        }
    }
    Ok(())
}

/// Core metadata must retain a translatable label for every built-in macro.
pub fn validate_builtin_macros(core: &str, locale: &str, entries: &[Entry]) -> Result<(), String> {
    let args: BTreeSet<_> = tokens(locale)?
        .windows(6)
        .filter_map(|w| match w {
            [
                Token::Word(object),
                Token::Symbol('.'),
                Token::Word(property),
                Token::Symbol('='),
                Token::Symbol('='),
                Token::String(id),
            ] if object == "m" && property == "arg" => Some(id.clone()),
            _ => None,
        })
        .collect();
    let mut id = None;
    let mut count = 0;
    for window in tokens(core)?.windows(3) {
        if let [Token::Word(field), Token::Symbol(':'), Token::String(value)] = window {
            if field == "id" {
                id = Some(value.clone());
            } else if field == "name"
                && let Some(id) = id.take()
            {
                count += 1;
                if !args.contains(&id) {
                    return Err(format!("missing built-in macro handler: {id}"));
                }
                if !entries
                    .iter()
                    .any(|entry| entry.context.is_empty() && entry.source == *value)
                {
                    return Err(format!("missing built-in macro translation: {value}"));
                }
            }
        }
    }
    if count == 0 {
        return Err("no built-in macro metadata found".into());
    }
    Ok(())
}

/// Imported std-widgets can add strings that are absent from our UI files.
/// Slint is pinned, so require its generated translation tables to be complete too.
pub fn validate_bundled(rust: &str) -> Result<(), String> {
    for name in [
        "_SLINT_TRANSLATED_STRINGS",
        "_SLINT_TRANSLATED_STRINGS_PLURALS",
    ] {
        let marker = format!("const {name} :");
        let start = rust
            .find(&marker)
            .ok_or_else(|| format!("missing generated Slint table: {name}"))?;
        let mut source = String::new();
        for token in tokens(&rust[start..])? {
            match token {
                Token::Symbol(';') => break,
                Token::String(value) => source = value,
                Token::Word(value) if value == "None" => {
                    return Err(format!("untranslated bundled Slint string near {source:?}"));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn po_wrapping_rejects_stale_continuations() {
        assert!(validate_po_wrapping("msgstr \"New instruction.\"\n\"Old instruction.\"").is_err());
        assert!(
            validate_po_wrapping("msgstr[0] \"New instruction.\"\n\"Old instruction.\"").is_err()
        );
        assert!(validate_po_wrapping("msgstr \"\"\n\"First part \"\n\"second part.\"").is_ok());
        assert!(
            validate_po_wrapping("msgstr \"Complete instruction.\"\n\nmsgid \"Other\"").is_ok()
        );
    }

    fn entry() -> Entry {
        Entry {
            source: "Hello {}".into(),
            translations: vec!["Привет {}".into()],
            ..Default::default()
        }
    }

    #[test]
    fn catalogs_use_their_own_plural_count_and_allow_shared_words() {
        let entries = [
            Entry {
                source: "Description".into(),
                translations: vec!["Description".into()],
                ..Default::default()
            },
            Entry {
                source: "{n} rule".into(),
                plural: Some("{n} rules".into()),
                translations: vec!["{n} règle".into(), "{n} règles".into()],
                ..Default::default()
            },
        ];
        assert!(validate_catalog(&entries, &[], &[], "", "", 2, false).is_ok());
        assert!(validate_catalog(&entries, &[], &[], "", "", 3, false).is_err());
        assert!(validate_catalog(&entries, &[], &[], "", "", 2, true).is_err());
    }

    #[test]
    fn catalog_rejects_duplicates_empty_fuzzy_and_broken_placeholders() {
        let check = |entries: &[Entry]| validate(entries, &[], &[], "", "");
        assert!(check(&[entry()]).is_ok());
        assert!(
            check(&[Entry {
                translations: vec!["Hello {}".into()],
                ..entry()
            }])
            .unwrap_err()
            .contains("untranslated")
        );
        assert!(
            check(&[entry(), entry()])
                .unwrap_err()
                .contains("duplicate")
        );
        for translations in [
            vec![],
            vec![String::new()],
            vec!["Привет".into()],
            vec!["Привет {n}".into()],
        ] {
            assert!(
                check(&[Entry {
                    translations,
                    ..entry()
                }])
                .is_err()
            );
        }
        assert!(
            check(&[Entry {
                fuzzy: true,
                ..entry()
            }])
            .unwrap_err()
            .contains("fuzzy")
        );
    }

    #[test]
    fn translations_can_reorder_positional_arguments() {
        let entry = Entry {
            source: "First {}, second {}".into(),
            translations: vec!["Второй {1}, первый {0}".into()],
            ..Default::default()
        };
        assert!(validate(std::slice::from_ref(&entry), &[], &[], "", "").is_ok());
        for translated in [
            "Первый {0}, второй {2}",
            "Первый {0}, второй {0}",
            "Первый {}",
        ] {
            assert!(
                validate(
                    &[Entry {
                        translations: vec![translated.into()],
                        ..entry.clone()
                    }],
                    &[],
                    &[],
                    "",
                    ""
                )
                .is_err()
            );
        }
        assert_eq!(
            placeholders("{{literal}} {} {1} {n}").unwrap(),
            placeholders("{n} {1} {0} {{текст}}").unwrap()
        );
    }

    #[test]
    fn catalog_requires_all_three_russian_plural_forms() {
        let plural = Entry {
            source: "{n} rule".into(),
            plural: Some("{n} rules".into()),
            translations: vec![
                "{n} правило".into(),
                "{n} правила".into(),
                "{n} правил".into(),
            ],
            ..Default::default()
        };
        let source = [("test.slint", "@tr(\"{n} rule\" | \"{n} rules\" % count)")];
        assert!(validate(std::slice::from_ref(&plural), &source, &[], "", "").is_ok());
        for translations in [
            vec!["{n} правило".into()],
            vec!["{n} правило".into(), "{n} правила".into(), "".into()],
        ] {
            assert!(
                validate(
                    &[Entry {
                        translations,
                        ..plural.clone()
                    }],
                    &source,
                    &[],
                    "",
                    ""
                )
                .is_err()
            );
        }
        assert!(
            validate(
                &[plural],
                &[("test.slint", "@tr(\"{n} rule\" | \"wrong\" % count)")],
                &[],
                "",
                ""
            )
            .is_err()
        );
    }

    #[test]
    fn coverage_checks_context_multiline_calls_comments_and_escapes() {
        let entries = [Entry {
            context: "Greeting".into(),
            ..entry()
        }];
        let source = [(
            "test.slint",
            "// @tr(\"ignored\")\n/* @tr(\"ignored too\") */\n@tr(\n \"Greeting\" => \"Hello {}\", name)",
        )];
        assert!(validate(&entries, &source, &[], "", "").is_ok());
        for source in [
            "@tr(\"Hello {}\", name)",
            "@tr(\"Other\" => \"Hello {}\", name)",
            "@tr(value)",
        ] {
            assert!(validate(&entries, &[("test.slint", source)], &[], "", "").is_err());
        }
        assert_eq!(
            tokens("\"a\\n\\\"b\\\"\"").unwrap(),
            vec![Token::String("a\n\"b\"".into())]
        );
    }

    #[test]
    fn every_builtin_macro_needs_a_translated_handler() {
        let core = "BuiltinMacro { id: \"sample\", name: \"Hello {}\" }";
        let locale = "if m.id == \"builtin-macro\" && m.arg == \"sample\" {}";
        assert!(validate_builtin_macros(core, locale, &[entry()]).is_ok());
        assert!(validate_builtin_macros(core, "", &[entry()]).is_err());
        assert!(validate_builtin_macros(core, locale, &[]).is_err());
        assert!(validate_builtin_macros("", locale, &[entry()]).is_err());
    }

    #[test]
    fn imported_widget_translations_cannot_fall_back() {
        let complete = "const _SLINT_TRANSLATED_STRINGS : X = [[Some(\"Select All\"), Some(\"Выделить всё\")]]; const _SLINT_TRANSLATED_STRINGS_PLURALS : X = [];";
        assert!(validate_bundled(complete).is_ok());
        assert!(
            validate_bundled(&complete.replace("Some(\"Выделить всё\")", "None"))
                .unwrap_err()
                .contains("Select All")
        );
        assert!(validate_bundled("").is_err());
    }

    #[test]
    fn literal_ui_labels_must_go_through_i18n() {
        for property in [
            "text",
            "title",
            "label",
            "accessible-label",
            "placeholder-text",
        ] {
            let text = format!("Text {{ {property}: \"Untranslated text\"; }}");
            assert!(
                validate(&[], &[("test.slint", &text)], &[], "", "")
                    .unwrap_err()
                    .contains("outside @tr")
            );
        }
        assert!(validate(&[], &[("test.slint", "Text { text: \"✓\"; }")], &[], "", "").is_ok());
    }

    #[test]
    fn coverage_checks_rust_text_and_message_handlers() {
        assert!(
            validate(
                &[entry()],
                &[],
                &[("Hello", "Hello {}")],
                "\"error\"",
                "if m.id == \"error\" {}"
            )
            .is_ok()
        );
        assert!(
            validate(&[], &[], &[("Hello", "Hello {}")], "", "")
                .unwrap_err()
                .contains("Rust translation")
        );
        assert!(
            validate(
                &[],
                &[],
                &[],
                "\"action-failed\"",
                "if m.id == \"error\" {}"
            )
            .unwrap_err()
            .contains("handler")
        );
    }

    #[test]
    fn orphan_check_rejects_unused_translations_and_handlers() {
        let slint = [("test.slint", "@tr(\"Hello {}\", name)")];
        let rust_source = "pub const SAVED_ID: &str = \"saved\";";
        let rust_ids = "SAVED_ID | \"error\"";
        let locale = "if m.id == \"saved\" {} if m.id == \"error\" {} if m.id == \"\" {}";
        assert!(
            validate_no_orphans(&[entry()], &slint, &[], rust_ids, rust_source, locale).is_ok()
        );

        assert!(
            validate_no_orphans(&[entry()], &[], &[], rust_ids, rust_source, locale)
                .unwrap_err()
                .contains("unused translation")
        );
        assert!(
            validate_no_orphans(
                &[entry()],
                &slint,
                &[],
                rust_ids,
                rust_source,
                "if m.id == \"stale\" {}"
            )
            .unwrap_err()
            .contains("unused Locale.text handler")
        );
    }
}
