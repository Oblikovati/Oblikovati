// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-in-place-component` (#4302).

mod given_steps;
mod then_props_bom_steps;
mod then_steps;
mod when_steps;

use crate::{
    a11y::A11yNode,
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, ensure_assembly_document, refresh_assembly_state,
        wait_for_field, wait_for_widget, wait_for_widget_checked,
    },
    steps::shell::live_controls::eventually,
    world::BddWorld,
};
use std::time::{Duration, Instant};

const SHOW_TIMEOUT: Duration = Duration::from_secs(10);

pub(super) const BLANK_ASSEMBLY_FIXTURE: &str = "fixtures/cad/blank-metric-assembly.oad";
pub(super) const PLANE_CONSTRAINT: &str = "Constrain sketch plane to selected face or plane";
pub(in crate::steps::assembly) const CREATE_DIALOG: &str = "Create In-Place Component";

pub(super) fn open_create_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if world.find_widget("New Component Name").is_ok() {
        return;
    }
    let _ = click_widget_live(world, "Create");
    let _ = wait_for_widget(world, "New Component Name");
    world.assembly.active_dialog = Some(CREATE_DIALOG.into());
}

pub(super) fn create_virtual_component(
    world: &mut BddWorld,
    name: &str,
    bom_structure: Option<&str>,
) {
    open_create_dialog(world);
    let _ = click_widget_live(world, "Virtual Component");
    enter_component_name(world, name);
    if let Some(structure) = bom_structure {
        choose_default_structure(world, structure);
    }
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "New Component Name");
    let _ = wait_for_widget(world, &format!("{name}:1"));
    refresh_assembly_state(world);
    world.assembly.active_dialog = None;
}

/// Replace the generated name and see the new one in the field.
pub(super) fn enter_component_name(world: &mut BddWorld, name: &str) {
    replace_field_text(world, "New Component Name", name);
    wait_for_field(world, "New Component Name", name);
}

/// Choose OK and keep the name in the field, by which the next steps find the component.
pub(in crate::steps::assembly) fn confirm_component(world: &mut BddWorld) {
    let name = wait_for_widget(world, "New Component Name").value;
    world.assembly.selected_occurrence = Some(name);
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "New Component Name");
    world.assembly.active_dialog = None;
}

pub(super) fn assert_new_component_row(world: &BddWorld) {
    let name = world.assembly.selected_occurrence.clone();
    assert_component_row(
        world,
        &name.expect("expected a component from an earlier step"),
    );
}

pub(super) fn replace_field_text(world: &mut BddWorld, field: &str, text: &str) {
    let _ = click_widget_live(world, field);
    let selected = world.key_combo(&[0xffe3], 0x0061);
    selected.unwrap_or_else(|e| panic!("select all in {field}: {e}"));
    let cleared = world.tap_key("BackSpace");
    cleared.unwrap_or_else(|e| panic!("clear {field}: {e}"));
    let typed = world.type_text(text);
    typed.unwrap_or_else(|e| panic!("type {text:?} in {field}: {e}"));
}

/// The caption above the list has the start of its name, but only the list opens on a click.
pub(super) fn open_structure_list(world: &mut BddWorld) {
    let list = wait_for_widget(world, "Default BOM Structure:").name;
    let _ = click_widget_live(world, &list);
}

pub(super) fn choose_default_structure(world: &mut BddWorld, structure: &str) {
    open_structure_list(world);
    let _ = click_widget_live(world, structure);
    let _ = wait_for_widget(world, &format!("Default BOM Structure: {structure}"));
}

/// Put the option in a known state, whatever the last window left.
pub(super) fn set_plane_constraint(world: &mut BddWorld, checked: bool) {
    if wait_for_widget(world, PLANE_CONSTRAINT).checked != checked {
        let _ = click_widget_live(world, PLANE_CONSTRAINT);
    }
    let _ = wait_for_widget_checked(world, PLANE_CONSTRAINT, checked);
}

/// Choose a template in the Template list of the window.
pub(super) fn choose_template(world: &mut BddWorld, file: &str) {
    let shown = wait_for_widget(world, "Template:").name;
    if !shown.ends_with(file) {
        let _ = click_widget_live(world, &shown);
        let _ = click_widget_live(world, file);
    }
    assert_template(world, file);
}

pub(super) fn assert_template(world: &BddWorld, file: &str) {
    let deadline = Instant::now() + SHOW_TIMEOUT;
    loop {
        let shown = wait_for_widget(world, "Template:").name;
        if shown.trim().ends_with(file) {
            return;
        }
        let waits = Instant::now() < deadline;
        assert!(waits, "expected template {file:?}, got {shown:?}");
    }
}

/// The browser row of the component, also while the component is edited in its assembly. Then the
/// wire lists the components of the edited document and not the ones of the assembly.
pub(super) fn assert_component_row(world: &BddWorld, name: &str) {
    wait_for_browser_row(world, &format!("{name}:1"));
}

/// The row has the picture of a component without a file.
pub(super) fn assert_virtual_icon(world: &BddWorld, row: &str) {
    assert_beside(world, row, "Virtual Component");
}

/// A text or a picture is in the line of a row.
pub(super) fn assert_beside(world: &BddWorld, row: &str, shown: &str) {
    eventually(&format!("{shown:?} beside {row:?}"), || {
        let nodes = world.query_widgets()?;
        if is_beside(&nodes, row, shown) {
            return Ok(());
        }
        let near: Vec<_> = nodes.iter().filter(|node| node.name == shown).collect();
        Err(format!("got {near:?}"))
    });
}

fn is_beside(nodes: &[A11yNode], row: &str, shown: &str) -> bool {
    let lines = |name: &str, role: Option<&str>| -> Vec<i16> {
        let named = nodes.iter().filter(|node| node.name.trim() == name);
        let named = named.filter(|node| role.is_none_or(|role| node.role == role));
        named.filter_map(|node| Some(node.center()?[1])).collect()
    };
    let shown = lines(shown, Some("label"));
    let mut rows = lines(row, None).into_iter();
    rows.any(|line| shown.iter().any(|own| (own - line).abs() < 8))
}

/// A document tab can have the same name as a browser row, thus the role is necessary.
pub(super) fn wait_for_browser_row(world: &BddWorld, name: &str) {
    let deadline = Instant::now() + SHOW_TIMEOUT;
    loop {
        let nodes = world.query_widgets().expect("query accessible widgets");
        let is_row = |node: &A11yNode| node.role == "tree item" && node.name.trim() == name;
        if nodes.iter().any(is_row) {
            return;
        }
        assert!(Instant::now() < deadline, "no browser row {name:?}");
    }
}

pub(super) fn pick_assembly_xy_plane(world: &mut BddWorld) {
    if world.find_widget("XY Plane").is_err() && world.find_widget("Origin").is_ok() {
        let _ = click_widget_live(world, "Origin");
    }
    let _ = click_widget_live(world, "XY Plane");
}

pub(super) fn choose_return(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Return");
    assert_widget_absent(world, "Return");
    refresh_assembly_state(world);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, role: &str, top: i16) -> A11yNode {
        A11yNode {
            name: name.into(),
            role: role.into(),
            bounds: Some([0, top, 16, 16]),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        }
    }

    #[test]
    fn a_picture_in_another_line_does_not_belong_to_the_row() {
        let row = node("Grease:1", "tree item", 100);
        let picture = "Virtual Component";
        let own = [row.clone(), node(picture, "label", 102)];
        assert!(is_beside(&own, "Grease:1", picture));
        let other = [row.clone(), node(picture, "label", 120)];
        assert!(!is_beside(&other, "Grease:1", picture));
        let option = [row, node(picture, "check box", 100)];
        assert!(!is_beside(&option, "Grease:1", picture));
    }
}
