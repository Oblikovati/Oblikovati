// SPDX-License-Identifier: GPL-2.0-only
//! The triad moves a grounded work point through the fields of its panel (#4432).

use super::{TriadHandle, length_text};
use crate::runtime::{
    DesktopRuntime,
    tests::part_panel_picks_tests::{click_at, frame, runtime_over_box, selection},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn opened() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("WorkPoint.Coordinates").unwrap();
    frame(&mut rt);
    rt
}

fn coordinates(rt: &Runtime) -> [String; 3] {
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    let values = tool.commit_values();
    ["x", "y", "z"].map(|field| match &values[field] {
        PanelValue::Expression(text) => text.clone(),
        other => panic!("{field}: {other:?}"),
    })
}

fn press(rt: &mut Runtime, position: [i32; 2], pressed: bool) -> bool {
    let input = ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    };
    rt.try_route_grounded_triad(&ViewportEvent::Input(input))
}

fn move_to(rt: &mut Runtime, position: [i32; 2]) -> bool {
    let input = ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    };
    rt.try_route_grounded_triad(&ViewportEvent::Input(input))
}

fn grip(rt: &Runtime, name: &str) -> [i32; 2] {
    let bar = rt.grounded_point_bar().expect("the triad");
    let handle = bar.handles.iter().find(|it| it.name == name);
    handle.unwrap_or_else(|| panic!("{name}: {bar:?}")).grip
}

#[test]
fn a_vertex_gives_its_coordinates_to_the_fields() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    assert_eq!(rt.grounded_place(), Some([0.0; 3]));
    click_at(&mut rt, [2.0, 1.0]);
    assert_eq!(coordinates(&rt), ["20 mm", "10 mm", "5 mm"]);
    assert!(selection(&rt, "start").is_empty(), "the point is grounded");
    assert_eq!(rt.grounded_place(), Some([2.0, 1.0, 0.5]));
}

#[test]
fn a_drag_of_a_handle_changes_only_its_coordinate() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    click_at(&mut rt, [2.0, 1.0]);
    let [x, y] = grip(&rt, "Move X");
    assert!(!move_to(&mut rt, [x, y]), "the view also needs the motion");
    assert_eq!(rt.grounded_point_bar().unwrap().tip, Some("Drag to move"));
    assert!(press(&mut rt, [x, y], true));
    assert!(move_to(&mut rt, [x + 40, y + 25]));
    assert!(press(&mut rt, [x + 40, y + 25], false));
    assert!(!press(&mut rt, [x + 40, y + 25], false), "no drag");
    let [moved, y, z] = rt.grounded_place().unwrap();
    assert!(moved > 2.1, "{moved}");
    assert_eq!([y, z], [1.0, 0.5]);
    // The triad follows the point.
    assert!((grip(&rt, "Move X")[0] - x - 40).abs() <= 1);
}

#[test]
fn the_triad_has_no_rotation_and_only_its_command_has_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    let bar = rt.grounded_point_bar().unwrap();
    assert!(bar.in_panel && bar.fields.is_empty());
    let turns = TriadHandle::ALL.iter().filter(|it| it.turns());
    let names: Vec<_> = turns.map(|it| it.name()).collect();
    assert!(bar.handles.iter().all(|it| !names.contains(&it.name)));
    rt.cancel_part_panel();
    assert_eq!(rt.grounded_point_bar(), None);
    rt.start_command("WorkPoint.AtReference").unwrap();
    assert_eq!(rt.grounded_point_bar(), None);
}

#[test]
fn the_text_of_a_coordinate_gives_the_same_number() {
    let units = UnitsOfMeasure::default();
    assert_eq!(length_text(&units, 2.54), "25.4 mm");
    for value in [1.0 / 3.0, -0.1, 0.0, 12.345_678_901_234_5] {
        let text = length_text(&units, value);
        let read = units.parse(&text, oblikovati_foundation::Dimension::Length);
        let apart = (read.unwrap().value - value).abs();
        assert!(apart <= f64::EPSILON * value.abs(), "{value}: {text}");
    }
}
