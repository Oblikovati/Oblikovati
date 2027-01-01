// SPDX-License-Identifier: GPL-2.0-only
//! The values of the panel of the selection tools (#4405).
use super::*;
use crate::runtime::pick_tools::TOOLS;

fn units() -> UnitsOfMeasure {
    UnitsOfMeasure::default()
}

fn edit(options: &mut PickOptions, name: &str, value: PanelValue) {
    options.edit(name, &value, &units()).unwrap();
}

fn press(options: &mut PickOptions, name: &str) {
    edit(options, name, PanelValue::Toggle(true));
}

fn panel_of(options: &PickOptions, command: &str) -> PropertyPanelSpec {
    let tool = TOOLS.iter().find(|tool| tool.command == command).unwrap();
    options.panel(tool, &units()).unwrap()
}

#[test]
fn all_off_disables_the_panel_and_reset_gives_the_usual_values() {
    let mut options = PickOptions::of(Some(PanelKind::Components));
    let can_ok = |options: &PickOptions| panel_of(options, "Select.PickComponent").actions.can_ok;
    assert!(can_ok(&options) && options.is_on(MESHES));
    press(&mut options, ALL_OFF);
    assert!(!can_ok(&options) && !options.is_on(MESHES));
    edit(&mut options, CURVES, PanelValue::Toggle(true));
    assert!(can_ok(&options));
    press(&mut options, RESET);
    assert_eq!(options, PickOptions::of(Some(PanelKind::Components)));
}

#[test]
fn the_chain_reads_its_gap_in_units_and_keeps_it_after_a_wrong_text() {
    let mut options = PickOptions::of(Some(PanelKind::Chain));
    assert_eq!(
        options.chain_limits(),
        ChainLimits {
            gap: 0.001,
            angle: None
        }
    );
    edit(&mut options, GAP, PanelValue::Expression("0.1 mm".into()));
    let wrong = PanelValue::Expression("-1 mm".into());
    assert!(options.edit(GAP, &wrong, &units()).is_err());
    assert!((options.chain_limits().gap - 0.01).abs() < 1e-12);
    press(&mut options, USUAL_TOLERANCES);
    assert_eq!(options.chain_limits().gap, 0.001);
    let panel = panel_of(&options, "Select.PickChain");
    assert!(panel.disabled_fields.contains(GAP));
    assert_eq!(panel.title, "Pick Chain Control");
}

#[test]
fn the_left_button_and_the_name_come_from_the_panel() {
    let mut options = PickOptions::of(Some(PanelKind::Objects));
    assert_eq!(
        (options.left_button(), options.name()),
        (PickChange::Toggle, None)
    );
    edit(
        &mut options,
        LEFT_BUTTON,
        PanelValue::Choice("Unpick".into()),
    );
    edit(&mut options, NAME, PanelValue::Text(" door_* ".into()));
    assert_eq!(options.left_button(), PickChange::Unpick);
    assert_eq!(options.name(), Some("door_*"));
}

#[test]
fn a_tool_without_options_has_no_panel_and_each_switch_is_off() {
    let options = PickOptions::of(None);
    assert!(options.panel(&TOOLS[1], &units()).is_none());
    assert!(!options.is_on(LASSO));
}
