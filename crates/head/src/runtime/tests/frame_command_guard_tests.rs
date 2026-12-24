// SPDX-License-Identifier: GPL-2.0-only
//! Each part of the window state has a writer. A part without one looks finished in the window,
//! but it never shows anything (#4439).

use std::{fs, path::Path};

const STATE: &str = "../gui/src/commands/state.rs";
/// The state is made in these sources; the other sources of the GUI only read it.
const WRITERS: [&str; 2] = ["src/runtime", "../gui/src/declarative"];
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
            text.push_str(&fs::read_to_string(&path).expect("source"));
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

/// `sources` has one space in place of each line break and indentation of rustfmt.
fn has_writer(sources: &str, field: &str) -> bool {
    let changed = CHANGES.iter().any(|change| {
        let written = sources.contains(&format!(".{field}{change}"));
        written || sources.contains(&format!(".{field} {change}"))
    });
    // A literal of the struct, or a list of fields that gets its values together.
    let named = [
        format!(" {field}: "),
        format!(" {field}, "),
        format!("commands.{field}, "),
    ];
    changed || named.iter().any(|name| sources.contains(name))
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
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let lost: Vec<_> = fields
        .into_iter()
        .filter(|field| !has_writer(&text, field))
        .collect();
    assert!(lost.is_empty(), "window state without a writer: {lost:?}");
}
