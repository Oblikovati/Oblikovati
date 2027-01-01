// SPDX-License-Identifier: GPL-2.0-only
//! The window of Subdiv Check Model: its options, its counts, and the table of its faults (#4405).

use super::{
    LocatorOptions,
    panel::{reset_button, section, switch},
    pick::amount_text,
    subdiv_check::{CageCheck, CageFault, CageFaults, MOST_LISTED},
    subdiv_check_fields::FORMS,
    table_tools::TableTools,
    table_view::note,
};
use crate::PartDocument;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

const TITLE: &str = "Subdiv Check Model";
const TABLE: &str = "cageFaults";
const COLUMNS: [&str; 4] = ["Problem", "Object", "Location", "Mark"];
/// The text while the tool waits for a selection.
const PROMPT: &str = "Pick one or more subdivs.";

/// The index of the fault, and its cells.
type FaultRow = (usize, Vec<String>);

/// The sections of the window with their checks.
const GROUPS: [(&str, &str, &[CageCheck]); 4] = [
    ("points", "Points", &[CageCheck::StarPoints]),
    (
        "polygons",
        "Polygons",
        &[CageCheck::Triangles, CageCheck::FacesBySides],
    ),
    ("cvs", "CVs", &[CageCheck::OverlappingCvs]),
    ("edges", "Edges", &[CageCheck::ShortEdges]),
];

fn check_controls(
    checks: &[CageCheck],
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelControlSpec> {
    let controls = checks.iter().flat_map(|check| {
        let limit = check.limit().map(|limit| limit.control(options, units));
        let is_on = check.is_on(options);
        [Some(switch(check.field(), check.label(), is_on)), limit]
    });
    controls.flatten().collect()
}

/// A limit has no effect while its check is off.
fn waiting_limits(options: &LocatorOptions) -> impl Iterator<Item = String> {
    let off = CageCheck::ALL.into_iter().filter(|it| !it.is_on(options));
    off.filter_map(|check| check.limit().map(|limit| limit.id.to_owned()))
}

/// The counts are above the options, because the user reads them during an edit of a form.
fn result_section(found: &CageFaults) -> PanelSection {
    let mut controls: Vec<_> = found.counts.iter().map(count_note).collect();
    controls.extend(found.unread.iter().enumerate().map(|(index, cause)| {
        let text = format!("Not checked: {cause}");
        note(format!("unread{index}"), text)
    }));
    if found.counts.values().any(|count| *count > MOST_LISTED) {
        let text = format!("The list shows the first {MOST_LISTED} of each check");
        controls.push(note("listed".into(), text));
    }
    section("results", "Results", controls)
}

fn count_note((check, count): (&CageCheck, &usize)) -> PanelControlSpec {
    let id = format!("{}Count", check.field());
    note(id, format!("{}: {count}", check.label()))
}

fn fault_table(rows: &[FaultRow]) -> PanelControlSpec {
    let row = |(index, cells): &FaultRow| {
        let cells = COLUMNS.iter().zip(cells);
        let cells = cells.map(|(title, text)| note(format!("{index}/{title}"), text.clone()));
        (index.to_string(), cells.collect())
    };
    PanelControlSpec::Table {
        id: TABLE.into(),
        columns: COLUMNS.map(String::from).to_vec(),
        rows: rows.iter().map(row).collect(),
        row_actions: vec!["Show".into()],
    }
}

/// The list of the faults in the order that the user chose; `None` without a fault.
fn list_section(
    fields: &[(String, PanelValue)],
    found: &CageFaults,
    units: &UnitsOfMeasure,
) -> Option<PanelSection> {
    let mut tools = TableTools::default();
    for (field, value) in fields {
        tools.take(field, value, TABLE);
    }
    let mut rows = fault_rows(&found.faults, units);
    tools.sort(COLUMNS.into_iter(), &mut rows, |row, index| &row.1[index]);
    (!rows.is_empty()).then(|| section("list", "List", vec![fault_table(&rows)]))
}

fn fault_rows(faults: &[CageFault], units: &UnitsOfMeasure) -> Vec<FaultRow> {
    let row = |fault: &CageFault| {
        let at = fault.at;
        let at = at.map(|part| amount_text(part, Dimension::Length, units));
        let [problem, object] = [&fault.problem, &fault.object].map(String::clone);
        vec![problem, object, at.join(", "), fault.mark.name.into()]
    };
    faults.iter().map(row).enumerate().collect()
}

impl PartDocument {
    /// The window of Subdiv Check Model with the changed `fields` and with what the checks `found`.
    /// The action of a row has the index of a fault.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let found = part.cage_faults(&[], &[]);
    /// let panel = part.subdiv_check_panel("Surface.SubdivCheckModel", &[], &found);
    /// assert_eq!(panel.title, "Subdiv Check Model");
    /// ```
    pub fn subdiv_check_panel(
        &self,
        command: &str,
        fields: &[(String, PanelValue)],
        found: &CageFaults,
    ) -> PropertyPanelSpec {
        let units = self.parameters().units();
        let options = &LocatorOptions::shown(fields, units);
        let mut panel = PropertyPanelSpec::new(command, TITLE);
        panel.sections = option_sections(options, units);
        panel.sections.insert(1, result_section(found));
        panel.sections.extend(list_section(fields, found, units));
        panel.disabled_fields = waiting_limits(options).collect();
        (panel.actions.can_apply, panel.actions.can_cancel) = (false, false);
        panel.actions.ok_label = "Close";
        // The window stays beside the model, thus it must not take the size of a large table.
        panel.has_small_tables = true;
        panel
    }

    /// Whether the `fields` of the window limit the check to the selected bodies.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(!part.checks_picked_forms(&[]), "the usual choice is Visible");
    /// ```
    pub fn checks_picked_forms(&self, fields: &[(String, PanelValue)]) -> bool {
        let units = self.parameters().units();
        FORMS.of(&LocatorOptions::shown(fields, units)) == 0
    }
}

fn option_sections(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<PanelSection> {
    let mut objects = vec![FORMS.control(options)];
    if FORMS.of(options) == 0 {
        objects.push(note("prompt".into(), PROMPT.into()));
    }
    objects.push(reset_button());
    let checks = GROUPS.map(|(id, title, checks)| {
        let controls = check_controls(checks, options, units);
        section(id, title, controls)
    });
    let control = section("control", "Control Options", objects);
    std::iter::once(control).chain(checks).collect()
}
