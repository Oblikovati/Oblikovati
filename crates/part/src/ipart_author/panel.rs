// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the member table.

use super::{
    COMMAND,
    draft::{IpartDraft, OTHER, TABS},
    tool::Choice,
};
use crate::ipart_factory::{
    IPART_COMPUTE, IPART_SUPPRESS, IpartColumn, IpartColumnKind, IpartMember, IpartNamingOptions,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};

/// The naming fields: (identity, label).
pub(super) const NAMING: [(&str, &str); 10] = [
    ("number_prefix", "Part Number Prefix"),
    ("number_separator", "Part Number Separator"),
    ("number_start", "Part Number Start"),
    ("number_step", "Part Number Step"),
    ("number_digits", "Part Number Digits"),
    ("name_prefix", "Member Name Prefix"),
    ("name_separator", "Member Name Separator"),
    ("name_start", "Member Name Start"),
    ("name_step", "Member Name Step"),
    ("name_digits", "Member Name Digits"),
];

/// The button that opens the page of the naming options.
pub(super) const OPTIONS: &str = "options";

/// The page of the naming options. It is in the place of the table until OK or Cancel.
pub(super) fn naming_page(naming: &IpartNamingOptions) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(COMMAND, "iPart Author: Options");
    spec.actions.can_apply = false;
    spec.sections = vec![section("naming", "Names", naming_controls(naming))];
    spec
}

pub(super) fn panel(draft: &IpartDraft, chosen: &Choice) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(COMMAND, "iPart Author");
    spec.actions.can_apply = false;
    spec.sections = vec![
        section("source", "Columns", source_controls(draft, chosen)),
        section(
            "members",
            "Members",
            vec![member_table(draft), button(OPTIONS, "Options", true)],
        ),
    ];
    if let Err(reason) = check(draft) {
        spec.diagnostics
            .push(Diagnostic::new(Severity::Error, "P007", reason));
    }
    spec
}

fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn source_controls(draft: &IpartDraft, chosen: &Choice) -> Vec<PanelControlSpec> {
    let items = draft.items(chosen.tab);
    let selected = items.iter().find(|(_, id)| *id == chosen.item);
    let in_table = selected.is_some_and(|(_, id)| draft.has_column(id));
    let mut controls = vec![choice("tab", "Source", TABS.map(String::from), chosen.tab)];
    if let Some((label, _)) = selected {
        let labels = items.iter().map(|(label, _)| label.clone());
        controls.push(choice("item", chosen.tab, labels, label));
    }
    if chosen.tab == OTHER {
        controls.push(button("add_value", "Click here to add value", true));
        if let Some((label, _)) = selected {
            controls.push(text("header", "Item Name", label));
        }
    } else {
        controls.push(button("add", ">>", selected.is_some() && !in_table));
    }
    controls.push(button("remove", "<<", in_table));
    controls
}

fn choice(
    id: &str,
    label: &str,
    options: impl IntoIterator<Item = String>,
    selected: &str,
) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.into_iter().collect(),
        selected: selected.into(),
        radio: true,
    }
}

fn button(id: &str, label: &str, enabled: bool) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: id.into(),
        label: label.into(),
        enabled,
    }
}

fn text(id: impl Into<String>, label: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required: false,
    }
}

fn member_table(draft: &IpartDraft) -> PanelControlSpec {
    let table = &draft.table;
    let headers = table.columns.iter().map(|column| column.header.clone());
    let rows = table
        .members
        .iter()
        .map(|member| member_row(member, &table.columns))
        .collect();
    PanelControlSpec::Table {
        id: "table".into(),
        columns: ["Member".into(), "Part Number".into()]
            .into_iter()
            .chain(headers)
            .collect(),
        rows,
        row_actions: vec!["Insert Row".into(), "Delete Row".into()],
    }
}

fn member_row(member: &IpartMember, columns: &[IpartColumn]) -> (String, Vec<PanelControlSpec>) {
    let cells = columns
        .iter()
        .enumerate()
        .map(|(at, column)| cell(member, at, column));
    let own = [
        text(cell_id(member, "name"), "Member", &member.member_name),
        text(
            cell_id(member, "number"),
            "Part Number",
            &member.part_number,
        ),
    ];
    (
        format!("row/{}", member.id),
        own.into_iter().chain(cells).collect(),
    )
}

fn cell_id(member: &IpartMember, column: impl std::fmt::Display) -> String {
    format!("cell/{}/{column}", member.id)
}

fn cell(member: &IpartMember, at: usize, column: &IpartColumn) -> PanelControlSpec {
    let id = cell_id(member, at);
    let value = member.values.get(&column.id).map_or("", String::as_str);
    if !matches!(column.kind, IpartColumnKind::Suppression { .. }) {
        return text(id, &column.header, value);
    }
    let states = [IPART_COMPUTE, IPART_SUPPRESS].map(String::from);
    let value = if value.is_empty() {
        IPART_COMPUTE
    } else {
        value
    };
    choice(&id, &column.header, states, value)
}

fn naming_controls(naming: &IpartNamingOptions) -> Vec<PanelControlSpec> {
    let values = naming_values(naming);
    let fields = NAMING
        .iter()
        .zip(&values)
        .map(|((id, label), value)| text(*id, label, value));
    let (number, name) = (naming.format_part_number(0), naming.format_member_name(0));
    let preview = PanelControlSpec::Note {
        id: "preview".into(),
        text: format!("First member: Part Number {number}, Member Name {name}"),
    };
    fields.chain([preview]).collect()
}

fn naming_values(naming: &IpartNamingOptions) -> [String; 10] {
    [
        naming.part_number_prefix.clone(),
        naming.part_number_separator.clone(),
        naming.part_number_start.to_string(),
        naming.part_number_increment.to_string(),
        naming.part_number_digits.to_string(),
        naming.member_name_prefix.clone(),
        naming.member_name_separator.clone(),
        naming.member_name_start.to_string(),
        naming.member_name_increment.to_string(),
        naming.member_name_digits.to_string(),
    ]
}

pub(super) fn set_naming(
    naming: &mut IpartNamingOptions,
    field: &str,
    value: &str,
) -> Result<(), String> {
    match field {
        "number_prefix" => naming.part_number_prefix = value.into(),
        "number_separator" => naming.part_number_separator = value.into(),
        "number_start" => naming.part_number_start = parse_naming_u32(field, value)?,
        "number_step" => naming.part_number_increment = parse_naming_u32(field, value)?,
        "number_digits" => naming.part_number_digits = parse_naming_digits(field, value)?,
        "name_prefix" => naming.member_name_prefix = value.into(),
        "name_separator" => naming.member_name_separator = value.into(),
        "name_start" => naming.member_name_start = parse_naming_u32(field, value)?,
        "name_step" => naming.member_name_increment = parse_naming_u32(field, value)?,
        "name_digits" => naming.member_name_digits = parse_naming_digits(field, value)?,
        other => return Err(format!("field {other:?}: expected a field of iPart Author")),
    }
    Ok(())
}

fn parse_naming_u32(field: &str, value: &str) -> Result<u32, String> {
    value
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("{field} {value:?}: expected a whole number"))
}

fn parse_naming_digits(field: &str, value: &str) -> Result<u8, String> {
    let digits = parse_naming_u32(field, value)?;
    u8::try_from(digits).map_err(|_| format!("{field} {digits}: expected 1..=8"))
}

/// Each member must give a part, not only the active one.
fn check(draft: &IpartDraft) -> Result<(), String> {
    draft.table.validate()?;
    for member in &draft.table.members {
        let mut parameters = draft.parameters.clone();
        for column in &draft.table.columns {
            let IpartColumnKind::Parameter { parameter_id } = column.kind else {
                continue;
            };
            let value = member.values.get(&column.id).map_or("", String::as_str);
            parameters
                .set_source(parameter_id, value)
                .map_err(|cause| {
                    let (name, header) = (&member.member_name, &column.header);
                    format!("{name}, {header} {value:?}: {cause}")
                })?;
        }
    }
    Ok(())
}
