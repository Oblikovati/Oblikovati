// SPDX-License-Identifier: GPL-2.0-only
//! Each part of the window state has a writer. A part without one looks finished in the window,
//! but it never shows anything (#4439).

use std::{fs, path::Path};

const STATE: &str = "../gui/src/commands/state.rs";
/// The state is made in these sources; the other sources of the GUI only read it.
const WRITERS: [&str; 2] = ["src/runtime", "../gui/src/declarative"];
const INLINE_TESTS: &str = "#[cfg(test)]\nmod tests {";
const CHANGES: [&str; 6] = [
    " = ",
    ".clone_from(",
    ".push(",
    ".extend(",
    ".insert(",
    ".entities",
];

fn sources(folder: &Path, text: &mut String) {
    for entry in fs::read_dir(folder).expect("source folder") {
        let path = entry.expect("source entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() && name != "tests" {
            sources(&path, text);
        }
        if name.ends_with(".rs") && !name.contains("test") {
            let source = fs::read_to_string(&path).expect("source");
            // A test of the window makes its own state, thus it is not a writer.
            text.push_str(source.split(INLINE_TESTS).next().unwrap_or_default());
        }
    }
}

fn state_fields(source: &str) -> Vec<&str> {
    let body = source
        .split_once("pub struct GuiCommandState {")
        .expect("struct")
        .1;
    let body = body
        .split_once(
            "
}",
        )
        .expect("end of the struct")
        .0;
    let lines = body
        .lines()
        .filter_map(|line| line.trim().strip_prefix("pub "));
    lines
        .filter_map(|line| Some(line.split_once(':')?.0))
        .collect()
}

/// One line for each function, without the line breaks and the indentation of rustfmt.
fn functions(sources: &str) -> Vec<String> {
    let text = sources.split_whitespace().collect::<Vec<_>>().join(" ");
    // A method on its own line; the rest of a literal (`..`) keeps its space.
    let text = text.replace(" .", ".").replace(",..", ", ..");
    text.split("fn ").skip(1).map(str::to_owned).collect()
}

fn last_word(text: &str) -> Option<&str> {
    let text = text.trim_end();
    text.rsplit(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
}

/// The names of the window state in one function: the borrowed state that it changes, and the
/// state that it makes. A different struct can have a field with the same name.
fn state_names(function: &str) -> Vec<&str> {
    let pieces: Vec<&str> = function.split(": &mut GuiCommandState").collect();
    let (_, borrowed) = pieces.split_last().expect("one piece");
    let mut names: Vec<&str> = borrowed.iter().filter_map(|it| last_word(it)).collect();
    let signature = function.split('{').next().unwrap_or_default();
    if signature.trim_end().ends_with("-> GuiCommandState") {
        let made = function.split("let mut ").skip(1);
        names.extend(made.filter_map(|it| it.split(' ').next()));
    }
    names
}

fn writes(function: &str, field: &str) -> bool {
    let changes = |name: &str| {
        let field = format!("{name}.{field}");
        let changed = CHANGES
            .iter()
            .any(|change| function.contains(&format!("{field}{change}")));
        // A list of fields that gets its values together.
        changed || function.contains(&format!("{field}, "))
    };
    let literal = function.split("= GuiCommandState {").nth(1);
    let literal = literal.and_then(|it| it.split("..GuiCommandState").next());
    let named = [format!(" {field}: "), format!(" {field}, ")];
    let made = literal.is_some_and(|it| named.iter().any(|name| it.contains(name)));
    made || state_names(function).into_iter().any(changes)
}

fn lost_fields<'a>(state: &'a str, sources: &str) -> Vec<&'a str> {
    let functions = functions(sources);
    let mut fields = state_fields(state);
    fields.retain(|field| !functions.iter().any(|one| writes(one, field)));
    fields
}

#[test]
fn each_field_of_the_window_state_has_a_writer() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR"));
    let state = fs::read_to_string(home.join(STATE)).expect("state");
    let fields = state_fields(&state);
    assert!(fields.len() > 80, "{} fields", fields.len());
    let mut text = String::new();
    for folder in WRITERS {
        sources(&home.join(folder), &mut text);
    }
    let lost = lost_fields(&state, &text);
    assert!(lost.is_empty(), "window state without a writer: {lost:?}");
}

/// The names of the fields are common words, thus a different struct could hide a lost field.
#[test]
fn a_field_of_a_different_struct_is_not_a_writer() {
    let state = "pub struct GuiCommandState {\n    pub theme: u8,\n    pub parts: u8,\n    pub undo: u8,\n    pub redo: u8,\n}";
    let own = "
        fn apply(&self, commands: &mut GuiCommandState) {
            commands
                .theme
                .clone_from(&self.theme);
            (
                commands.undo,
                commands.redo,
            ) = (1, 2);
        }
        fn build(&self) -> GuiCommandState {
            let mut made = GuiCommandState { parts, ..GuiCommandState::default() };
            made
        }";
    assert_eq!(lost_fields(state, own), [""; 0]);
    let different = "
        fn keep(&mut self, commands: &GuiCommandState) {
            self.frame.theme = commands.theme;
            self.parts.push(1);
            let mut undo = Steps { undo: 1, redo, ..Steps::default() };
            undo.redo = 2;
        }";
    assert_eq!(
        lost_fields(state, different),
        ["theme", "parts", "undo", "redo"]
    );
}
