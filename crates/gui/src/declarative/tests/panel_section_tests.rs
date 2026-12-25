// SPDX-License-Identifier: GPL-2.0-only
//! A section that the user opens moves into the view, one time (#4432).
use super::panel_tests::{click, draw_once, small_context};
use super::{full_test_panel_spec, *};
use crate::GuiAccessibleWidget;

/// A long first section, and a second one that is closed until the user opens it.
fn spec_with_closed_section() -> PropertyPanelSpec {
    let mut spec = full_test_panel_spec();
    spec.presets.clear();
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
