// SPDX-License-Identifier: GPL-2.0-only
//! A section that the user opens moves into the view, one time (#4432).
use super::panel_tests::{click, draw_once, small_context};
use super::{full_test_panel_spec, *};
use crate::GuiAccessibleWidget;

/// A long first section, and a second one that is closed until the user opens it.
fn spec_with_closed_section() -> PropertyPanelSpec {
    let mut spec = full_test_panel_spec();
    let boxes = |name: &str, count: usize| {
        let toggle = |at: usize| PanelControlSpec::Toggle {
            id: format!("{name}{at}"),
            label: format!("{name} {at}"),
            checked: false,
        };
        (0..count).map(toggle).collect::<Vec<_>>()
    };
    let section = |name: &str, collapsed: bool, count: usize| PanelSection {
        id: name.into(),
        title: name.into(),
        collapsed,
        controls: boxes(name, count),
    };
    spec.sections = vec![section("Input", false, 6), section("Advanced", true, 16)];
    spec
}

fn is_visible(widgets: &[GuiAccessibleWidget], label: &str) -> bool {
    let found = widgets.iter().find(|widget| widget.label == label);
    !found
        .unwrap_or_else(|| panic!("no widget {label:?}: {widgets:?}"))
        .is_scrolled_away()
}

/// The command gives a new spec after each change, and its closed sections are closed again. The
/// panel took that for a new click on the header, thus each change moved the fields away.
#[test]
fn a_change_of_a_field_does_not_move_the_panel_to_an_open_section() {
    let mut ctx = small_context();
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec_with_closed_section());
    click(&mut panel, &mut ctx, "Advanced");
    let opened = draw_once(&mut panel, &mut ctx);
    assert!(is_visible(&opened, "Advanced 5"));
    assert!(!is_visible(&opened, "Input 0"), "the open section is first");
    ctx.io_mut().add_mouse_wheel_event([0., 20.]);
    // The host sends the spec again in each frame.
    for _ in 0..3 {
        panel.update_spec(spec_with_closed_section());
        draw_once(&mut panel, &mut ctx);
    }
    let after = draw_once(&mut panel, &mut ctx);
    assert!(is_visible(&after, "Input 0"), "{after:?}");
}

/// Two selections, and more boxes than the window can show.
fn spec_with_selections(selected_count: usize) -> PropertyPanelSpec {
    let mut spec = spec_with_closed_section();
    spec.sections.truncate(1);
    let selector = |label: &str| PanelControlSpec::Selector {
        id: label.into(),
        label: label.into(),
        kind: oblikovati_command_core::SelectorKind::Face,
        min_count: 1,
        max_count: Some(1),
        selected_count,
    };
    let fields = spec.sections[0].controls.iter().cycle().take(40).cloned();
    let selectors = ["Start", "End"].map(selector);
    spec.sections[0].controls = selectors.into_iter().chain(fields).collect();
    spec
}

/// The boxes that the user sees without a movement of the panel.
fn visible_boxes(spec: PropertyPanelSpec) -> usize {
    let mut ctx = small_context();
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    draw_once(&mut panel, &mut ctx);
    let widgets = draw_once(&mut panel, &mut ctx);
    let boxes = widgets.iter().filter(|it| it.label.starts_with("Input "));
    boxes.filter(|it| !it.is_scrolled_away()).count()
}

/// The hints of two missing selections hid "Propagate to parent view" in the Break panel (#4427).
#[test]
fn a_missing_selection_takes_no_room_from_the_fields_but_a_fault_does() {
    let complete = visible_boxes(spec_with_selections(1));
    assert_eq!(visible_boxes(spec_with_selections(0)), complete);
    let too_many = visible_boxes(spec_with_selections(2));
    assert!(too_many < complete, "{too_many} of {complete} boxes");
}

/// Two selections, and boxes that each have a name of their own.
fn spec_with_named_boxes(selected_count: usize) -> PropertyPanelSpec {
    let mut spec = spec_with_selections(selected_count);
    let boxes = spec_with_closed_section().sections.remove(1).controls;
    spec.sections[0].controls.truncate(2);
    spec.sections[0].controls.extend(boxes);
    spec
}

fn last_visible_box(widgets: &[GuiAccessibleWidget]) -> String {
    let is_box = |it: &&GuiAccessibleWidget| it.label.starts_with("Advanced ");
    let mut boxes = widgets.iter().filter(is_box);
    let last = boxes.rfind(|it| !it.is_scrolled_away());
    last.expect("a visible box").label.clone()
}

/// A change that gives the panel a fault or more rows hid the field of the change (#4405).
#[test]
fn the_field_of_the_last_change_stays_in_the_view() {
    let mut ctx = small_context();
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec_with_named_boxes(1));
    draw_once(&mut panel, &mut ctx);
    let last = last_visible_box(&draw_once(&mut panel, &mut ctx));
    click(&mut panel, &mut ctx, &last);
    // Two names come above the box, and two faults come below the fields.
    let names = |id: &str| (id.to_owned(), vec!["Edge ".repeat(40)]);
    panel.show_pick_names(["Start", "End"].map(names).into());
    panel.update_spec(spec_with_named_boxes(2));
    for _ in 0..3 {
        draw_once(&mut panel, &mut ctx);
    }
    let after = draw_once(&mut panel, &mut ctx);
    assert!(is_visible(&after, &last), "{last}");
}
